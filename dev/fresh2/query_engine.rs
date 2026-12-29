//! An in-memory query engine: SQL subset -> plan of boxed iterators -> table output.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub enum Datum {
    Null,
    Int(i64),
    Real(f64),
    Text(Rc<str>),
}

impl fmt::Display for Datum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Datum::Null => f.pad("NULL"),
            Datum::Int(i) => fmt::Display::fmt(i, f),
            Datum::Real(r) => match f.width() {
                Some(w) => write!(f, "{r:>w$.2}"),
                None => write!(f, "{r:.2}"),
            },
            Datum::Text(s) => f.pad(s),
        }
    }
}

impl From<i64> for Datum { fn from(v: i64) -> Self { Datum::Int(v) } }
impl From<f64> for Datum { fn from(v: f64) -> Self { Datum::Real(v) } }
impl From<&str> for Datum { fn from(v: &str) -> Self { Datum::Text(Rc::from(v)) } }
impl<T: Into<Datum>> From<Option<T>> for Datum {
    fn from(v: Option<T>) -> Self { v.map_or(Datum::Null, Into::into) }
}

impl Datum {
    fn compare(&self, other: &Datum) -> Option<Ordering> {
        use Datum::*;
        match (self, other) {
            (Null, _) | (_, Null) => None,
            (Int(a), Int(b)) => Some(a.cmp(b)),
            (Text(a), Text(b)) => Some(a.cmp(b)),
            (Int(a), Real(b)) => (*a as f64).partial_cmp(b),
            (Real(a), Int(b)) => a.partial_cmp(&(*b as f64)),
            (Real(a), Real(b)) => a.partial_cmp(b),
            _ => None,
        }
    }
    /// Total order for sorting and grouping: NULL first, then numbers, then text.
    fn total(&self, other: &Datum) -> Ordering {
        fn rank(d: &Datum) -> u8 {
            match d { Datum::Null => 0, Datum::Int(_) | Datum::Real(_) => 1, Datum::Text(_) => 2 }
        }
        rank(self).cmp(&rank(other)).then_with(|| self.compare(other).unwrap_or(Ordering::Equal))
    }
    fn truthy(&self) -> bool {
        !matches!(self, Datum::Null | Datum::Int(0))
    }
}

#[derive(Clone, PartialEq)]
struct Key(Vec<Datum>);
impl Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}
impl Ord for Key {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.iter().zip(&o.0).map(|(a, b)| a.total(b)).find(|c| c.is_ne()).unwrap_or(self.0.len().cmp(&o.0.len()))
    }
}

type Row = Vec<Datum>;
type Rows<'a> = Box<dyn Iterator<Item = Row> + 'a>;
type Res<T> = Result<T, String>;

struct Table { columns: Vec<&'static str>, rows: Vec<Row> }

macro_rules! table {
    ($($col:ident),+ ; $([$($v:expr),+ $(,)?]),* $(,)?) => {
        Table { columns: vec![$(stringify!($col)),+], rows: vec![$(vec![$(Datum::from($v)),+]),*] }
    };
}

#[derive(Debug, Clone, PartialEq)]
enum Tok { Word(String), Str(String), Num(String), Sym(&'static str) }

fn lex(sql: &str) -> Res<Vec<Tok>> {
    let mut out = vec![];
    let mut it = sql.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        match c {
            _ if c.is_whitespace() => {}
            '\'' => {
                let mut s = String::new();
                loop {
                    match it.next() {
                        Some((_, '\'')) if it.next_if(|&(_, c)| c == '\'').is_some() => s.push('\''),
                        Some((_, '\'')) => break,
                        Some((_, c)) => s.push(c),
                        None => return Err(format!("unterminated string at {i}")),
                    }
                }
                out.push(Tok::Str(s));
            }
            'a'..='z' | 'A'..='Z' | '_' | '0'..='9' => {
                let mut end = i + 1;
                while let Some((j, _)) = it.next_if(|(_, c)| c.is_ascii_alphanumeric() || *c == '_' || *c == '.') {
                    end = j + 1;
                }
                let w = &sql[i..end];
                out.push(if c.is_ascii_digit() { Tok::Num(w.into()) } else { Tok::Word(w.to_lowercase()) });
            }
            _ => {
                const SYMS: &[&str] = &["<=", ">=", "<>", "=", "<", ">", "(", ")", ",", "*", "+", "-", "/"];
                let s = SYMS.iter().find(|s| sql[i..].starts_with(**s)).ok_or_else(|| format!("bad character {c:?} at {i}"))?;
                if s.len() == 2 { it.next(); }
                out.push(Tok::Sym(s));
            }
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Col(String),
    Lit(Datum),
    Bin(Box<Expr>, &'static str, Box<Expr>),
    Not(Box<Expr>),
    IsNull(Box<Expr>, bool),
    Agg(String, Option<Box<Expr>>),
}

struct Parser { toks: std::vec::IntoIter<Tok>, look: Option<Tok> }

impl Parser {
    fn new(toks: Vec<Tok>) -> Self {
        let mut toks = toks.into_iter();
        let look = toks.next();
        Parser { toks, look }
    }
    fn advance(&mut self) -> Option<Tok> { std::mem::replace(&mut self.look, self.toks.next()) }
    fn word(&mut self, w: &str) -> bool {
        let hit = matches!(&self.look, Some(Tok::Word(x)) if x == w);
        if hit { self.advance(); }
        hit
    }
    fn sym(&mut self, s: &str) -> bool {
        let hit = matches!(self.look, Some(Tok::Sym(x)) if x == s);
        if hit { self.advance(); }
        hit
    }
    fn need(&mut self, w: &str) -> Res<()> {
        if self.word(w) { Ok(()) } else { Err(format!("expected {}, found {:?}", w.to_uppercase(), self.look)) }
    }
    fn ident(&mut self) -> Res<String> {
        match self.advance() {
            Some(Tok::Word(w)) => Ok(w),
            other => Err(format!("expected a name, found {other:?}")),
        }
    }
    fn list<T>(&mut self, mut f: impl FnMut(&mut Self) -> Res<T>) -> Res<Vec<T>> {
        let mut v = vec![f(self)?];
        while self.sym(",") { v.push(f(self)?); }
        Ok(v)
    }

    fn expr(&mut self) -> Res<Expr> { self.level(0) }

    fn level(&mut self, n: usize) -> Res<Expr> {
        const LEVELS: [&[&str]; 5] = [&["or"], &["and"], &["=", "<>", "<=", ">=", "<", ">"], &["+", "-"], &["*", "/"]];
        if n == 2 && self.word("not") { return Ok(Expr::Not(Box::new(self.level(2)?))); }
        let Some(ops) = LEVELS.get(n) else { return self.primary() };
        let mut lhs = self.level(n + 1)?;
        'next: loop {
            for op in ops.iter() {
                if self.sym(op) || self.word(op) {
                    lhs = Expr::Bin(Box::new(lhs), op, Box::new(self.level(n + 1)?));
                    continue 'next;
                }
            }
            if n == 2 && self.word("is") {
                let negated = self.word("not");
                self.need("null")?;
                lhs = Expr::IsNull(Box::new(lhs), negated);
            }
            return Ok(lhs);
        }
    }

    fn primary(&mut self) -> Res<Expr> {
        match self.advance() {
            Some(Tok::Num(n)) => Ok(Expr::Lit(if n.contains('.') {
                Datum::Real(n.parse().map_err(|_| format!("bad number {n}"))?)
            } else {
                Datum::Int(n.parse::<i64>().map_err(|e| format!("bad number {n}: {e}"))?)
            })),
            Some(Tok::Str(s)) => Ok(Expr::Lit(s.as_str().into())),
            Some(Tok::Sym("(")) => {
                let e = self.expr()?;
                if self.sym(")") { Ok(e) } else { Err("missing )".into()) }
            }
            Some(Tok::Word(w)) if w == "null" => Ok(Expr::Lit(Datum::Null)),
            Some(Tok::Word(w)) => {
                if !self.sym("(") { return Ok(Expr::Col(w)); }
                let arg = if self.sym("*") { None } else { Some(Box::new(self.expr()?)) };
                if !self.sym(")") { return Err(format!("missing ) after {w}")); }
                Ok(Expr::Agg(w, arg))
            }
            other => Err(format!("unexpected {}", other.map_or("end of query".to_string(), |t| format!("{t:?}")))),
        }
    }
}

struct Query {
    select: Vec<(Expr, String)>,
    from: String,
    join: Option<(String, Expr)>,
    filter: Option<Expr>,
    group: Vec<Expr>,
    order: Vec<(Expr, bool)>,
    limit: Option<usize>,
}

fn parse(sql: &str) -> Res<Query> {
    let p = &mut Parser::new(lex(sql)?);
    p.need("select")?;
    let mut n = 0;
    let select = p.list(|p| {
        n += 1;
        let e = p.expr()?;
        let name = if p.word("as") { p.ident()? } else {
            match &e { Expr::Col(c) => c.clone(), Expr::Agg(f, _) => f.clone(), _ => format!("column{n}") }
        };
        Ok((e, name))
    })?;
    p.need("from")?;
    let from = p.ident()?;
    let join = if p.word("join") {
        let t = p.ident()?;
        p.need("on")?;
        Some((t, p.expr()?))
    } else { None };
    let filter = p.word("where").then(|| p.expr()).transpose()?;
    let group = if p.word("group") { p.need("by")?; p.list(Parser::expr)? } else { vec![] };
    let order = if p.word("order") {
        p.need("by")?;
        p.list(|p| Ok((p.expr()?, p.word("desc") || { p.word("asc"); false })))?
    } else { vec![] };
    let limit = match p.word("limit") {
        true => match p.primary()? { Expr::Lit(Datum::Int(n)) => Some(n as usize), e => return Err(format!("bad limit {e:?}")) },
        false => None,
    };
    match &p.look { None => Ok(Query { select, from, join, filter, group, order, limit }), Some(t) => Err(format!("trailing {t:?}")) }
}

type Eval<'q> = Box<dyn Fn(&[Row]) -> Datum + 'q>;

fn arith(op: &str, a: Datum, b: Datum) -> Datum {
    let to_f = |d: &Datum| match d { Datum::Int(i) => Some(*i as f64), Datum::Real(r) => Some(*r), _ => None };
    match (op, &a, &b) {
        ("+", Datum::Int(a), Datum::Int(b)) => Datum::Int(a + b),
        ("-", Datum::Int(a), Datum::Int(b)) => Datum::Int(a - b),
        ("*", Datum::Int(a), Datum::Int(b)) => Datum::Int(a * b),
        ("/", Datum::Int(a), Datum::Int(b)) => a.checked_div(*b).into(),
        _ => match (to_f(&a), to_f(&b)) {
            (Some(x), Some(y)) => Datum::Real(match op { "+" => x + y, "-" => x - y, "*" => x * y, _ => x / y }),
            _ => Datum::Null,
        },
    }
}

fn compile<'q>(e: &'q Expr, cols: &HashMap<String, usize>) -> Res<Eval<'q>> {
    Ok(match e {
        Expr::Lit(d) => Box::new(move |_| d.clone()),
        Expr::Col(c) => {
            let i = *cols.get(c).ok_or_else(|| format!("no column {c}"))?;
            Box::new(move |rows| rows.first().map_or(Datum::Null, |r| r[i].clone()))
        }
        Expr::Not(e) => { let f = compile(e, cols)?; Box::new(move |r| Datum::Int(!f(r).truthy() as i64)) }
        Expr::IsNull(e, neg) => { let f = compile(e, cols)?; Box::new(move |r| Datum::Int(((f(r) == Datum::Null) != *neg) as i64)) }
        Expr::Bin(a, op, b) => {
            let (f, g) = (compile(a, cols)?, compile(b, cols)?);
            let cmp = |test: fn(Ordering) -> bool, f: Eval<'q>, g: Eval<'q>| -> Eval<'q> {
                Box::new(move |r| f(r).compare(&g(r)).map(|o| test(o) as i64).into())
            };
            match *op {
                "and" => Box::new(move |r| Datum::Int((f(r).truthy() && g(r).truthy()) as i64)),
                "or" => Box::new(move |r| Datum::Int((f(r).truthy() || g(r).truthy()) as i64)),
                "=" => cmp(Ordering::is_eq, f, g),
                "<>" => cmp(Ordering::is_ne, f, g),
                "<" => cmp(Ordering::is_lt, f, g),
                "<=" => cmp(Ordering::is_le, f, g),
                ">" => cmp(Ordering::is_gt, f, g),
                ">=" => cmp(Ordering::is_ge, f, g),
                op => Box::new(move |r| arith(op, f(r), g(r))),
            }
        }
        Expr::Agg(name, None) if name == "count" => Box::new(|rows| Datum::Int(rows.len() as i64)),
        Expr::Agg(name, None) => return Err(format!("{name}(*) makes no sense")),
        Expr::Agg(name, Some(arg)) => {
            let f = compile(arg, cols)?;
            let values = move |rows: &[Row]| -> Vec<Datum> {
                rows.iter().map(|r| f(std::slice::from_ref(r))).filter(|d| *d != Datum::Null).collect()
            };
            match name.as_str() {
                "count" => Box::new(move |r| Datum::Int(values(r).len() as i64)),
                "sum" => Box::new(move |r| values(r).into_iter().reduce(|a, b| arith("+", a, b)).unwrap_or(Datum::Null)),
                "min" => Box::new(move |r| values(r).into_iter().min_by(Datum::total).unwrap_or(Datum::Null)),
                "max" => Box::new(move |r| values(r).into_iter().max_by(Datum::total).unwrap_or(Datum::Null)),
                "avg" => Box::new(move |r| {
                    let v = values(r);
                    let n = v.len() as f64;
                    v.into_iter().reduce(|a, b| arith("+", a, b)).map(|s| arith("/", s, Datum::Real(n))).unwrap_or(Datum::Null)
                }),
                _ => return Err(format!("unknown function {name}")),
            }
        }
    })
}

fn has_aggregate(e: &Expr) -> bool {
    match e {
        Expr::Agg(..) => true,
        Expr::Bin(a, _, b) => has_aggregate(a) || has_aggregate(b),
        Expr::Not(e) | Expr::IsNull(e, _) => has_aggregate(e),
        Expr::Col(_) | Expr::Lit(_) => false,
    }
}

struct Db(BTreeMap<&'static str, Table>);

impl Db {
    fn run(&self, sql: &str) -> Res<(Vec<String>, Vec<Row>)> {
        let q = parse(sql)?;
        let table = |n: &str| self.0.get(n).ok_or_else(|| format!("no table {n}"));
        let mut cols = HashMap::new();
        let base = table(&q.from)?;
        let mut add = |name: &str, t: &Table, off: usize| {
            for (i, c) in t.columns.iter().enumerate() {
                cols.entry(c.to_string()).or_insert(i + off);
                cols.insert(format!("{name}.{c}"), i + off);
            }
        };
        add(&q.from, base, 0);
        let mut rows: Rows = Box::new(base.rows.iter().cloned());
        if let Some((name, on)) = &q.join {
            let right = table(name)?;
            add(name, right, base.columns.len());
            let on = compile(on, &cols)?;
            rows = Box::new(rows.flat_map(|l| right.rows.iter().map(move |r| [&l[..], &r[..]].concat())).filter(move |r| on(std::slice::from_ref(r)).truthy()));
        }
        if let Some(f) = &q.filter {
            let f = compile(f, &cols)?;
            rows = Box::new(rows.filter(move |r| f(std::slice::from_ref(r)).truthy()));
        }
        let grouped = !q.group.is_empty() || q.select.iter().any(|(e, _)| has_aggregate(e));
        let groups: Vec<Vec<Row>> = if grouped {
            let keys = q.group.iter().map(|e| compile(e, &cols)).collect::<Res<Vec<_>>>()?;
            let mut map: BTreeMap<Key, Vec<Row>> = BTreeMap::new();
            if keys.is_empty() { map.insert(Key(vec![]), vec![]); }
            for r in rows {
                let k = Key(keys.iter().map(|k| k(std::slice::from_ref(&r))).collect());
                map.entry(k).or_default().push(r);
            }
            map.into_values().collect()
        } else {
            rows.map(|r| vec![r]).collect()
        };
        let select = q.select.iter().map(|(e, _)| compile(e, &cols)).collect::<Res<Vec<_>>>()?;
        let order = q.order.iter().map(|(e, desc)| {
            let alias = q.select.iter().find(|(_, n)| matches!(e, Expr::Col(c) if c == n)).map(|(e, _)| e);
            Ok((compile(alias.unwrap_or(e), &cols)?, *desc))
        }).collect::<Res<Vec<_>>>()?;
        let mut out: Vec<(Vec<Datum>, Row)> = groups.iter().map(|g| {
            (order.iter().map(|(f, _)| f(g)).collect(), select.iter().map(|f| f(g)).collect())
        }).collect();
        out.sort_by(|a, b| {
            a.0.iter().zip(&b.0).zip(&order).fold(Ordering::Equal, |acc, ((x, y), (_, desc))| {
                acc.then_with(|| if *desc { y.total(x) } else { x.total(y) })
            })
        });
        Ok((q.select.iter().map(|s| s.1.clone()).collect(), out.into_iter().map(|p| p.1).take(q.limit.unwrap_or(usize::MAX)).collect()))
    }
}

fn show(names: &[String], rows: &[Row]) {
    let widths: Vec<usize> = names.iter().enumerate()
        .map(|(i, n)| rows.iter().map(|r| r[i].to_string().len()).chain([n.len()]).max().unwrap()).collect();
    println!("  {}", names.iter().zip(&widths).map(|(n, w)| format!("{n:^w$}")).collect::<Vec<_>>().join(" | "));
    println!("  {}", widths.iter().map(|w| "-".repeat(*w)).collect::<Vec<_>>().join("-+-"));
    for r in rows {
        let cells: Vec<String> = r.iter().zip(&widths).map(|(d, &w)| match d {
            Datum::Text(_) | Datum::Null => format!("{d:<w$}"),
            _ => format!("{d:>w$}"),
        }).collect();
        println!("  {}", cells.join(" | "));
    }
}

fn main() {
    let db = Db(BTreeMap::from([
        ("staff", table! { id, name, dept, salary;
            [1, "Ada", 10, 5200.5], [2, "Brian", 10, 4100.0], [3, "Cleo", 20, 6100.25],
            [4, "Dmitri", 30, 3900.0], [5, "Edsger", 20, 4100.0], [6, "Fay", None::<i64>, 2500.75] }),
        ("dept", table! { id, title, floor; [10, "Research", 3], [20, "Sales", 1], [30, "O'Brien Lab", None::<i64>], [40, "Empty", 2] }),
    ]));
    for sql in [
        "SELECT name, salary FROM staff WHERE salary >= 4100 ORDER BY salary DESC, name",
        "select title, count(*) as n, avg(salary) as mean, max(name) from staff join dept on dept = dept.id group by title order by n desc, title desc",
        "select count(*), sum(salary), min(dept), count(dept) from staff",
        "select sum(salary) as s, count(*) from staff where id > 100",
        "select name, id * 10 + 1 as code, 7 / (id - 1) as q from staff where not dept = 10 or dept is null order by id desc limit 3",
        "select title from dept where floor is not null and title <> 'Sales'",
        "select id from dept where title = 'O''Brien Lab'",
        "select dept, max(salary) - min(salary) as spread from staff group by dept",
        "select 1 + 2 * 3 - 4 / 2 as x, 1.5 * 2, (1 + 2) * 3 from dept limit 1",
        "select nope from staff",
        "select name from nowhere",
        "select name staff",
        "select name from staff where",
        "select name from staff where name = 'x",
        "select sum(*) from staff",
        "select median(id) from staff",
        "select id from staff limit name",
        "select id ; from staff",
        "select 99999999999999999999 from staff",
    ] {
        println!("> {sql}");
        match db.run(sql) {
            Ok((names, rows)) => { show(&names, &rows); println!("  ({} row{})", rows.len(), if rows.len() == 1 { "" } else { "s" }); }
            Err(e) => println!("  error: {e}"),
        }
    }
}
