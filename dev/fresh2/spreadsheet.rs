//! Spreadsheet: formula parser, dependency graph, incremental recalculation, error values.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::iter::Peekable;
use std::str::{CharIndices, FromStr};

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct CellRef {
    row: u32,
    col: u32,
}

impl fmt::Display for CellRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut letters = Vec::new();
        let mut c = self.col + 1;
        while c > 0 {
            letters.push(b'A' + ((c - 1) % 26) as u8);
            c = (c - 1) / 26;
        }
        letters.reverse();
        write!(f, "{}{}", std::str::from_utf8(&letters).map_err(|_| fmt::Error)?, self.row + 1)
    }
}
impl fmt::Debug for CellRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}
impl FromStr for CellRef {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        let split = s.find(|c: char| c.is_ascii_digit()).ok_or(())?;
        let (letters, digits) = s.split_at(split);
        if letters.is_empty() || letters.len() > 3 || !letters.bytes().all(|b| b.is_ascii_alphabetic()) {
            return Err(());
        }
        let col = letters.bytes().fold(0, |a, b| a * 26 + (b.to_ascii_uppercase() - b'A') as u32 + 1) - 1;
        let row = digits.parse::<u32>().ok().and_then(|r| r.checked_sub(1)).ok_or(())?;
        Ok(CellRef { row, col })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Fault {
    Div0,
    Value,
    Cycle,
    Name,
    Num,
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(Fault),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Empty => f.pad(""),
            Value::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => f.pad(&format!("{n:.0}")),
            Value::Number(n) => f.pad(&format!("{:.6}", n).trim_end_matches('0').to_string()),
            Value::Text(t) => f.pad(t),
            Value::Bool(b) => f.pad(if *b { "TRUE" } else { "FALSE" }),
            Value::Error(e) => f.pad(match e {
                Fault::Div0 => "#DIV/0!",
                Fault::Value => "#VALUE!",
                Fault::Cycle => "#CYCLE!",
                Fault::Name => "#NAME?",
                Fault::Num => "#NUM!",
            }),
        }
    }
}

impl From<Result<Value, Fault>> for Value {
    fn from(r: Result<Value, Fault>) -> Value {
        r.unwrap_or_else(Value::Error)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Lit(Value),
    Ref(CellRef),
    Range(CellRef, CellRef),
    Neg(Box<Expr>),
    Percent(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op { Add, Sub, Mul, Div, Pow, Concat, Eq, Ne, Lt, Gt, Le, Ge }

struct Parser<'s> {
    src: &'s str,
    it: Peekable<CharIndices<'s>>,
}

type PResult<T> = Result<T, String>;

impl<'s> Parser<'s> {
    fn parse(src: &'s str) -> PResult<Expr> {
        let mut p = Parser { src, it: src.char_indices().peekable() };
        let e = p.comparison()?;
        match p.peek() {
            None => Ok(e),
            Some(c) => Err(format!("unexpected {c:?} at {}", p.pos())),
        }
    }
    fn peek(&mut self) -> Option<char> {
        while self.it.next_if(|(_, c)| c.is_whitespace()).is_some() {}
        self.it.peek().map(|&(_, c)| c)
    }
    fn pos(&mut self) -> usize {
        self.it.peek().map_or(self.src.len(), |&(i, _)| i)
    }
    fn eat(&mut self, c: char) -> bool {
        self.peek() == Some(c) && self.it.next().is_some()
    }

    fn comparison(&mut self) -> PResult<Expr> {
        let lhs = self.concat()?;
        let op = match self.peek() {
            Some('=') => Op::Eq,
            Some('<') => Op::Lt,
            Some('>') => Op::Gt,
            _ => return Ok(lhs),
        };
        self.it.next();
        let op = match (op, self.it.peek().map(|p| p.1)) {
            (Op::Lt, Some('=')) => Op::Le,
            (Op::Lt, Some('>')) => Op::Ne,
            (Op::Gt, Some('=')) => Op::Ge,
            (op, _) => return Ok(Expr::Bin(op, lhs.into(), self.concat()?.into())),
        };
        self.it.next();
        Ok(Expr::Bin(op, lhs.into(), self.concat()?.into()))
    }
    fn left(&mut self, ops: &[(char, Op)], next: fn(&mut Self) -> PResult<Expr>) -> PResult<Expr> {
        let mut e = next(self)?;
        while let Some(&(_, op)) = self.peek().and_then(|c| ops.iter().find(|o| o.0 == c)) {
            self.it.next();
            e = Expr::Bin(op, Box::new(e), Box::new(next(self)?));
        }
        Ok(e)
    }
    fn concat(&mut self) -> PResult<Expr> {
        self.left(&[('&', Op::Concat)], Self::sum)
    }
    fn sum(&mut self) -> PResult<Expr> {
        self.left(&[('+', Op::Add), ('-', Op::Sub)], Self::term)
    }
    fn term(&mut self) -> PResult<Expr> {
        self.left(&[('*', Op::Mul), ('/', Op::Div)], Self::power)
    }
    fn power(&mut self) -> PResult<Expr> {
        self.left(&[('^', Op::Pow)], Self::unary)
    }
    fn unary(&mut self) -> PResult<Expr> {
        if self.eat('-') {
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        let mut e = self.atom()?;
        while self.eat('%') {
            e = Expr::Percent(Box::new(e));
        }
        Ok(e)
    }
    fn atom(&mut self) -> PResult<Expr> {
        let c = self.peek().ok_or("formula ends too early")?;
        let start = self.pos();
        match c {
            '(' => {
                self.it.next();
                let e = self.comparison()?;
                if self.eat(')') { Ok(e) } else { Err(format!("missing ) for ( at {start}")) }
            }
            '"' => {
                self.it.next();
                let text: String = self.it.by_ref().map(|(_, c)| c).take_while(|&c| c != '"').collect();
                Ok(Expr::Lit(Value::Text(text)))
            }
            '0'..='9' | '.' => {
                while self.it.next_if(|(_, c)| c.is_ascii_digit() || *c == '.').is_some() {}
                let end = self.pos();
                let word = self.src[start..end].trim();
                word.parse().map(|n| Expr::Lit(Value::Number(n))).map_err(|_| format!("bad number {word:?}"))
            }
            c if c.is_alphabetic() => {
                while self.it.next_if(|(_, c)| c.is_alphanumeric()).is_some() {}
                let end = self.it.peek().map_or(self.src.len(), |p| p.0);
                let word = self.src[start..end].to_uppercase();
                if self.eat('(') {
                    let mut args = vec![];
                    if !self.eat(')') {
                        loop {
                            args.push(self.comparison()?);
                            if self.eat(')') {
                                break;
                            }
                            if !self.eat(',') {
                                return Err(format!("expected , or ) in {word} at {}", self.pos()));
                            }
                        }
                    }
                    return Ok(Expr::Call(word, args));
                }
                match (word.as_str(), word.parse::<CellRef>()) {
                    ("TRUE", _) => Ok(Expr::Lit(Value::Bool(true))),
                    ("FALSE", _) => Ok(Expr::Lit(Value::Bool(false))),
                    (_, Ok(a)) if self.eat(':') => {
                        let Expr::Ref(b) = self.atom()? else { return Err("range needs two cells".into()) };
                        Ok(Expr::Range(CellRef { row: a.row.min(b.row), col: a.col.min(b.col) }, CellRef { row: a.row.max(b.row), col: a.col.max(b.col) }))
                    }
                    (_, Ok(a)) => Ok(Expr::Ref(a)),
                    (_, Err(())) => Ok(Expr::Lit(Value::Error(Fault::Name))),
                }
            }
            c => Err(format!("unexpected {c:?} at {start}")),
        }
    }
}

fn cells(a: CellRef, b: CellRef) -> impl Iterator<Item = CellRef> + Clone {
    (a.row..=b.row).flat_map(move |row| (a.col..=b.col).map(move |col| CellRef { row, col }))
}

impl Expr {
    fn refs(&self, out: &mut BTreeSet<CellRef>) {
        match self {
            Expr::Lit(_) => {}
            Expr::Ref(r) => { out.insert(*r); }
            Expr::Range(a, b) => out.extend(cells(*a, *b)),
            Expr::Neg(e) | Expr::Percent(e) => e.refs(out),
            Expr::Bin(_, a, b) => [a, b].into_iter().for_each(|e| e.refs(out)),
            Expr::Call(_, args) => args.iter().for_each(|a| a.refs(out)),
        }
    }
}

#[derive(Default)]
struct Sheet {
    formulas: HashMap<CellRef, Expr>,
    values: BTreeMap<CellRef, Value>,
    dependents: HashMap<CellRef, BTreeSet<CellRef>>,
    evaluations: usize,
}

fn number(v: &Value) -> Result<f64, Fault> {
    match v {
        Value::Empty => Ok(0.0),
        Value::Number(n) => Ok(*n),
        Value::Bool(b) => Ok(*b as u8 as f64),
        Value::Text(t) => t.trim().parse().map_err(|_| Fault::Value),
        Value::Error(e) => Err(*e),
    }
}

impl Sheet {
    fn set(&mut self, at: &str, input: &str) -> PResult<Vec<CellRef>> {
        let at: CellRef = at.parse().map_err(|()| format!("bad cell {at:?}"))?;
        let expr = match input.strip_prefix('=') {
            Some(f) => Some(Parser::parse(f).map_err(|e| format!("{at}: {e}"))?),
            None => None,
        };
        if let Some(old) = self.formulas.remove(&at) {
            let mut refs = BTreeSet::new();
            old.refs(&mut refs);
            for r in refs {
                if let Some(d) = self.dependents.get_mut(&r) {
                    d.remove(&at);
                }
            }
        }
        match expr {
            Some(e) => {
                let mut refs = BTreeSet::new();
                e.refs(&mut refs);
                refs.into_iter().for_each(|r| { self.dependents.entry(r).or_default().insert(at); });
                self.formulas.insert(at, e);
            }
            None => {
                let v = match input {
                    "" => Value::Empty,
                    _ => input.parse().map(Value::Number).unwrap_or_else(|_| Value::Text(input.into())),
                };
                self.values.insert(at, v);
            }
        }
        Ok(self.recalculate(at))
    }

    /// Depth first order of everything that depends on `start`; cells on a cycle get an error.
    fn recalculate(&mut self, start: CellRef) -> Vec<CellRef> {
        #[derive(PartialEq, Clone, Copy)]
        enum Mark { Open, Done }
        fn visit(s: &Sheet, c: CellRef, marks: &mut HashMap<CellRef, Mark>, order: &mut Vec<CellRef>, path: &mut Vec<CellRef>, bad: &mut HashSet<CellRef>) {
            match marks.get(&c) {
                Some(Mark::Done) => return,
                Some(Mark::Open) => {
                    let from = path.iter().rposition(|&p| p == c).unwrap();
                    bad.extend(&path[from..]);
                    return;
                }
                None => {}
            }
            marks.insert(c, Mark::Open);
            path.push(c);
            for &d in s.dependents.get(&c).into_iter().flatten() {
                visit(s, d, marks, order, path, bad);
            }
            path.pop();
            marks.insert(c, Mark::Done);
            order.push(c);
        }
        let (mut order, mut bad) = (vec![], HashSet::new());
        visit(self, start, &mut HashMap::new(), &mut order, &mut vec![], &mut bad);
        order.reverse();
        let mut changed = vec![];
        for c in order {
            let Some(e) = self.formulas.get(&c) else { continue };
            self.evaluations += 1;
            let v = if bad.contains(&c) { Value::Error(Fault::Cycle) } else { self.eval(e).into() };
            if self.values.insert(c, v.clone()) != Some(v) {
                changed.push(c);
            }
        }
        changed
    }

    fn value(&self, r: CellRef) -> Value {
        self.values.get(&r).cloned().unwrap_or(Value::Empty)
    }

    fn eval(&self, e: &Expr) -> Result<Value, Fault> {
        let num = |e: &Expr| self.eval(e).and_then(|v| number(&v));
        let n = match e {
            Expr::Lit(Value::Error(f)) => return Err(*f),
            Expr::Lit(v) => return Ok(v.clone()),
            Expr::Ref(r) => return match self.value(*r) { Value::Error(f) => Err(f), v => Ok(v) },
            Expr::Range(..) => return Err(Fault::Value),
            Expr::Neg(e) => -num(e)?,
            Expr::Percent(e) => num(e)? / 100.0,
            Expr::Bin(Op::Concat, a, b) => return Ok(Value::Text(format!("{}{}", self.eval(a)?, self.eval(b)?))),
            Expr::Bin(op @ (Op::Eq | Op::Ne | Op::Lt | Op::Gt | Op::Le | Op::Ge), a, b) => {
                let (a, b) = (self.eval(a)?, self.eval(b)?);
                let ord = match (&a, &b) {
                    (Value::Text(x), Value::Text(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
                    _ => number(&a)?.partial_cmp(&number(&b)?).ok_or(Fault::Num)?,
                };
                return Ok(Value::Bool(match op {
                    Op::Eq => ord.is_eq(), Op::Ne => ord.is_ne(), Op::Lt => ord.is_lt(),
                    Op::Gt => ord.is_gt(), Op::Le => ord.is_le(), _ => ord.is_ge(),
                }));
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (num(a)?, num(b)?);
                match op {
                    Op::Add => a + b,
                    Op::Sub => a - b,
                    Op::Mul => a * b,
                    Op::Div if b == 0.0 => return Err(Fault::Div0),
                    Op::Div => a / b,
                    Op::Pow => a.powf(b),
                    _ => unreachable!("{op:?} was handled above"),
                }
            }
            Expr::Call(name, args) => return self.call(name, args),
        };
        if n.is_finite() { Ok(Value::Number(n)) } else { Err(Fault::Num) }
    }

    fn call(&self, name: &str, args: &[Expr]) -> Result<Value, Fault> {
        match (name, args) {
            ("IF", [c, t, rest @ ..]) => {
                return if number(&self.eval(c)?)? != 0.0 { self.eval(t) } else { rest.first().map_or(Ok(Value::Bool(false)), |e| self.eval(e)) };
            }
            ("IFERROR", [a, b]) => return self.eval(a).or_else(|_| self.eval(b)),
            ("LEN", [a]) => return Ok(Value::Number(self.eval(a)?.to_string().chars().count() as f64)),
            ("ROUND", [a, d]) => {
                let k = 10f64.powi(number(&self.eval(d)?)? as i32);
                return Ok(Value::Number((number(&self.eval(a)?)? * k).round() / k));
            }
            _ => {}
        }
        let mut numbers: Vec<f64> = vec![];
        for a in args {
            match a {
                Expr::Range(a, b) => {
                    for c in cells(*a, *b) {
                        match self.value(c) {
                            Value::Number(n) => numbers.push(n),
                            Value::Error(e) => return Err(e),
                            _ => {}
                        }
                    }
                }
                e => numbers.push(number(&self.eval(e)?)?),
            }
        }
        let n = numbers.len() as f64;
        let sum: f64 = numbers.iter().sum();
        Ok(Value::Number(match name {
            "SUM" => sum,
            "COUNT" => n,
            "AVERAGE" if numbers.is_empty() => return Err(Fault::Div0),
            "AVERAGE" => sum / n,
            "MIN" => numbers.iter().copied().min_by(f64::total_cmp).unwrap_or(0.0),
            "MAX" => numbers.iter().copied().max_by(f64::total_cmp).unwrap_or(0.0),
            "PRODUCT" => numbers.iter().product(),
            _ => return Err(Fault::Name),
        }))
    }
}

impl fmt::Display for Sheet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let used = self.values.iter().filter(|(_, v)| **v != Value::Empty).map(|(k, _)| k);
        let (rows, cols) = used.fold((0, 0), |(r, c), k| (r.max(k.row + 1), c.max(k.col + 1)));
        let widths: Vec<usize> = (0..cols)
            .map(|col| (0..rows).map(|row| self.value(CellRef { row, col }).to_string().chars().count()).max().unwrap_or(0).max(3))
            .collect();
        write!(f, "   ")?;
        for (c, w) in widths.iter().enumerate() {
            let name = CellRef { row: 0, col: c as u32 }.to_string();
            write!(f, "|{:^w$}", &name[..name.len() - 1])?;
        }
        for row in 0..rows {
            write!(f, "\n{:>3}", row + 1)?;
            for (col, w) in widths.iter().enumerate() {
                match self.value(CellRef { row, col: col as u32 }) {
                    v @ Value::Number(_) => write!(f, "|{v:>w$}")?,
                    v @ (Value::Error(_) | Value::Bool(_)) => write!(f, "|{v:^w$}")?,
                    v => write!(f, "|{v:<w$}")?,
                }
            }
        }
        Ok(())
    }
}

fn main() {
    let mut s = Sheet::default();
    let inputs = [
        ("A1", "item"), ("B1", "qty"), ("C1", "price"), ("D1", "total"),
        ("A2", "Käse"), ("B2", "3"), ("C2", "4.25"), ("D2", "=B2*C2"),
        ("A3", "bread"), ("B3", "2"), ("C3", "1.999"), ("D3", "=B3*C3"),
        ("A4", "olives"), ("B4", ""), ("C4", "7"), ("D4", "=B4*C4"),
        ("A6", "sum"), ("D6", "=SUM(D2:D4)"), ("A7", "tax"), ("D7", "=ROUND(D6*19%, 2)"),
        ("A8", "grand"), ("D8", "=D6+D7"), ("B8", "=IF(D8>20,\"much\",\"little\")"), ("C8", "=AVERAGE(B2:B4)/COUNT(D2:D4)"),
    ];
    for (at, v) in inputs {
        s.set(at, v).unwrap();
    }
    println!("{s}");
    println!("changed {:?}", s.set("B4", "1"));
    println!("changed {:?}", s.set("A3", "rolls"));
    println!("changed {:?}", s.set("C2", "free"));
    println!("{s}");
    println!("changed {:?}", s.set("C2", " 5 "));

    let mut t = Sheet::default();
    for (at, v) in [("A1", "=B1+1"), ("B1", "=C1*2"), ("C1", "=A1"), ("D1", "=C1"), ("E1", "=IFERROR(D1, \"loop!\")")] {
        println!("{at} {v:<22} {:?}", t.set(at, v).unwrap());
    }
    println!("{t}");
    println!("{:?}", t.set("C1", "10"));
    println!("{t}");
    println!("{} and {} evaluations", s.evaluations, t.evaluations);

    let mut u = Sheet::default();
    u.set("AA10", "2").unwrap();
    for (i, f) in [
        "=1/0", "=\"a\"+1", "=\"12\"+1", "=2^3^2", "=-2^2", "=50%%", "=1<>2", "=\"Abc\"=\"aBC\"", "=\"x\"&1+2&TRUE", "=foo", "=NOPE(1)", "=MAX(3,1,AA10:AB11)",
        "=MIN(Z1:Z9)", "=(0-1)^0.5", "=AA10:AA11", "=LEN(\"größe\")", "=1e", "=PRODUCT(2,3,7)/4", "=IF(0,1)", "=1/3", "=99999999*99999999",
    ].iter().enumerate() {
        let at = CellRef { row: i as u32, col: 1 };
        match u.set(&at.to_string(), f) {
            Ok(_) => println!("{f:<24} {}", u.value(at)),
            Err(e) => println!("{f:<24} {e}"),
        }
    }
    for f in ["=", "=1+", "=(1", "=SUM(1 2)", "=1 2", "=A1:5", "=1.2.3", "=€"] {
        println!("{f:<10} {}", u.set("A1", f).unwrap_err());
    }
    println!("{:?} {:?} {}", u.set("1A", "x"), u.set("A0", "x"), "zz1048576".parse::<CellRef>().unwrap());
}
