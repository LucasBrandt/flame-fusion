// Numbers that go through memory on their way, and come out where they went in. Code that has to do without the vector
// instructions of a processor puts four u32 into a union, takes two u64 out of it, makes a u128 of them, hands that to a closure,
// and does all of it backwards again: `[a[0] ^ b[0], a[1] ^ b[1], ..]` is what is left when nobody looks at the steps between.
//
// So a call of a function that comes to nothing but such steps is worked out here, on the Ruby of the functions, once all of that is
// there. Values are followed bit by bit as far as they are needed. Whatever is not known to be harmless ends the attempt, and the
// call stays: nothing in here may panic, write, or depend on what else happens, so that nobody can tell when it is done, or whether.
use std::collections::HashMap;
use std::rc::Rc;

use crate::codegen::Gen;
use crate::places::{plain, FIRST_MARK, MARK};

#[derive(Clone, Debug)]
enum Node {
    Int(u128),
    Name(String), // of a variable, an `@x`, or self
    Const(String),
    List(Vec<Node>),
    Code(Vec<String>, Rc<Node>),
    At(Box<Node>, Vec<Node>), // `x[..]`
    Send(Box<Node>, String, Vec<Node>), // `.()` has no name
    Call(Option<Box<Node>>, usize, Vec<Node>), // a function of the program's, by its number
    Op(char, Box<Node>, Box<Node>), // `<` and `>` are shifts
}

#[derive(Debug)]
struct Body {
    params: Vec<String>,
    steps: Vec<(String, Node)>,
    result: Node,
}

// Some of the bits of a number.
#[derive(Clone, Debug)]
enum Part {
    Known(u128),
    Text(String), // Ruby for it, which can stand anywhere
}

type Lanes = Vec<(u32, Part)>; // how many bits, the lowest first

#[derive(Clone, Debug)]
enum Value {
    Place(String), // what is there already
    Bits(Lanes),
    List(Vec<Value>),
    Made(String, Vec<Value>),
    Union(String, Vec<Value>), // the type of what is in it, a list of numbers
    Code(Vec<String>, Rc<Node>, Rc<HashMap<String, Value>>),
}

// The most that is worth following.
const DEEP: usize = 12;
const LONG: usize = 1200;

// ---- reading ----

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> char {
        self.text[self.at..].chars().next().unwrap_or('\0')
    }

    fn lines(&mut self) {
        while self.peek() == ' ' || self.peek() == '\n' {
            self.at += 1;
        }
    }

    fn eat(&mut self, s: &str) -> bool {
        let hit = self.text[self.at..].starts_with(s);
        if hit {
            self.at += s.len();
        }
        hit
    }

    fn need(&mut self, s: &str) -> Option<()> {
        if self.eat(s) { Some(()) } else { None }
    }

    fn word(&mut self) -> String {
        let rest = &self.text[self.at..];
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        self.at += end;
        rest[..end].to_string()
    }

    // `\u{1}12\u{2}`, or `\u{3}12\u{2}` for a class
    fn number(&mut self) -> Option<usize> {
        let end = self.at + self.text[self.at..].find('\u{2}')?;
        let n = self.text[self.at + 1..end].parse().ok()?;
        self.at = end + 1;
        Some(n)
    }

    fn names(&mut self) -> Option<Vec<String>> {
        let mut out = Vec::new();
        while !self.eat(")") {
            let n = self.word();
            if n.is_empty() {
                return None;
            }
            out.push(n);
            self.eat(", ");
        }
        Some(out)
    }

    fn list(&mut self, close: &str) -> Option<Vec<Node>> {
        let mut out = Vec::new();
        while !self.eat(close) {
            out.push(self.expr(0)?);
            if !self.eat(", ") {
                self.need(close)?;
                break;
            }
        }
        Some(out)
    }

    // Ruby has `|` and `^` on the lowest of these levels, then `&`, the shifts, `+` and `*`.
    fn expr(&mut self, level: usize) -> Option<Node> {
        if level == 5 {
            return self.chain();
        }
        let mut left = self.expr(level + 1)?;
        loop {
            let ops: &[&str] = match level {
                0 => &[" | ", " ^ "],
                1 => &[" & "],
                2 => &[" << ", " >> "],
                3 => &[" + "],
                _ => &[" * "],
            };
            let Some(op) = ops.iter().find(|op| self.text[self.at..].starts_with(**op)) else {
                return Some(left);
            };
            self.at += op.len();
            let right = self.expr(level + 1)?;
            left = Node::Op(op.chars().nth(1).unwrap(), Box::new(left), Box::new(right));
        }
    }

    fn chain(&mut self) -> Option<Node> {
        let mut x = self.first()?;
        loop {
            if self.eat("[") {
                x = Node::At(Box::new(x), self.list("]")?);
            } else if self.eat(".(") {
                x = Node::Send(Box::new(x), String::new(), self.list(")")?);
            } else if self.eat(".") {
                if self.peek() == '\u{1}' {
                    let n = self.number()?;
                    let args = if self.eat("(") { self.list(")")? } else { Vec::new() };
                    x = Node::Call(Some(Box::new(x)), n, args);
                    continue;
                }
                let name = self.word();
                if name.is_empty() {
                    return None;
                }
                let args = if self.eat("(") { self.list(")")? } else { Vec::new() };
                x = Node::Send(Box::new(x), name, args);
            } else {
                return Some(x);
            }
        }
    }

    fn first(&mut self) -> Option<Node> {
        let c = self.peek();
        if self.eat("->(") {
            let params = self.names()?;
            self.need(" { ")?;
            let body = self.expr(0)?;
            self.need(" }")?;
            return Some(Node::Code(params, Rc::new(body)));
        }
        if self.eat("(") {
            let x = self.expr(0)?;
            self.need(")")?;
            return Some(x);
        }
        if self.eat("[") {
            return Some(Node::List(self.list("]")?));
        }
        if self.eat("begin\n") {
            self.lines();
            let x = self.expr(0)?;
            self.lines();
            self.need("end")?;
            return Some(x);
        }
        match c {
            '\u{1}' => {
                let n = self.number()?;
                self.need("(")?;
                Some(Node::Call(None, n, self.list(")")?))
            }
            '\u{3}' => {
                let from = self.at;
                self.number()?;
                Some(Node::Const(self.text[from..self.at].to_string()))
            }
            '@' => {
                self.at += 1;
                Some(Node::Name(format!("@{}", self.word())))
            }
            '0'..='9' => {
                let digits = self.word().replace('_', "");
                let n = match digits.strip_prefix("0x") {
                    Some(hex) => u128::from_str_radix(hex, 16),
                    None => digits.parse(),
                };
                n.ok().map(Node::Int)
            }
            '-' => {
                self.at += 1;
                match self.first()? {
                    Node::Int(n) => Some(Node::Const(format!("-{}", n))),
                    _ => None,
                }
            }
            'A'..='Z' => {
                let from = self.at;
                self.word();
                while self.eat("::") {
                    self.word();
                }
                Some(Node::Const(self.text[from..self.at].to_string()))
            }
            'a'..='z' | '_' => {
                let w = self.word();
                if ["nil", "true", "false", "if", "case", "while", "return", "not", "yield", "super", "raise", "puts", "print", "loop"].contains(&w.as_str()) || self.peek() == '(' { None } else { Some(Node::Name(w)) }
            }
            _ => None,
        }
    }

    fn body(&mut self) -> Option<Body> {
        self.need("def ")?;
        self.eat("self.");
        self.number()?;
        let params = if self.eat("(") { self.names()? } else { Vec::new() };
        let mut steps = Vec::new();
        loop {
            self.lines();
            let from = self.at;
            let name = self.word();
            if !name.is_empty() && self.eat(" = ") {
                steps.push((name, self.expr(0)?));
                self.need("\n")?;
                continue;
            }
            self.at = from;
            let result = self.expr(0)?;
            self.lines();
            self.need("end")?;
            return if self.at == self.text.len() { Some(Body { params, steps, result }) } else { None };
        }
    }
}

// ---- bits ----

fn width(lanes: &Lanes) -> u32 {
    lanes.iter().map(|(n, _)| *n).sum()
}

fn ones(n: u32) -> u128 {
    if n >= 128 { u128::MAX } else { (1 << n) - 1 }
}

// A number of the program's own, in as few bits as it needs.
fn known(n: u128) -> Lanes {
    vec![((128 - n.leading_zeros()).max(1), Part::Known(n))]
}

// What there is between two edges: a piece, or things that are known.
fn single(lanes: &Lanes) -> Option<Part> {
    if lanes.len() == 1 {
        return Some(lanes[0].1.clone());
    }
    let (mut at, mut sum) = (0, 0);
    for (n, p) in lanes {
        let Part::Known(k) = p else { return None };
        if at + n > 128 && *k > 0 {
            return None;
        }
        sum |= if *k > 0 { k << at } else { 0 };
        at += n;
    }
    Some(Part::Known(sum))
}

struct Melt<'a> {
    gen: &'a Gen,
    bodies: HashMap<usize, Option<Rc<Body>>>,
    promising: HashMap<usize, bool>,
    pieces: Vec<String>, // the Ruby that was put together for this call
    saved: usize, // objects that nobody needs any more
}

impl<'a> Melt<'a> {
    fn worked(&mut self, wide: u32, text: String) -> Lanes {
        self.pieces.push(text.clone());
        vec![(wide, Part::Text(text))]
    }

    // All of it as one number.
    fn whole(&mut self, lanes: &Lanes) -> Option<Lanes> {
        if lanes.len() == 1 {
            return Some(lanes.clone());
        }
        let mut at = 0;
        let mut parts = Vec::new();
        for (n, p) in lanes {
            match p {
                Part::Known(0) => {}
                Part::Known(k) => parts.push(if at + n <= 128 { (k << at).to_string() } else { return None }),
                Part::Text(t) => parts.push(if at == 0 { t.clone() } else { format!("({} << {})", t, at) }),
            }
            at += n;
        }
        Some(match parts.len() {
            0 => vec![(at, Part::Known(0))],
            1 => self.worked(at, parts.remove(0)),
            _ => self.worked(at, format!("({})", parts.join(" | "))),
        })
    }

    // The lowest `n` bits, and the others.
    fn cut(&mut self, lanes: &Lanes, n: u32) -> (Lanes, Lanes) {
        let (mut low, mut high): (Lanes, Lanes) = (Vec::new(), Vec::new());
        let mut at = 0;
        for (w, p) in lanes {
            if at + w <= n {
                low.push((*w, p.clone()));
            } else if at >= n {
                high.push((*w, p.clone()));
            } else {
                let k = n - at;
                match p {
                    Part::Known(x) => {
                        low.push((k, Part::Known(x & ones(k))));
                        high.push((w - k, Part::Known(x >> k)));
                    }
                    Part::Text(t) => {
                        let (a, b) = (format!("({} & {})", t, ones(k)), format!("({} >> {})", t, k));
                        low.extend(self.worked(k, a));
                        high.extend(self.worked(w - k, b));
                    }
                }
            }
            at += w;
        }
        (low, high)
    }

    fn padded(lanes: &Lanes, n: u32) -> Lanes {
        let mut out = lanes.clone();
        let have = width(lanes);
        if have < n {
            out.push((n - have, Part::Known(0)));
        }
        out
    }

    fn op(&mut self, op: char, a: &Lanes, b: &Lanes) -> Option<Lanes> {
        match op {
            '<' | '>' => {
                let (1, Some((_, Part::Known(k)))) = (b.len(), b.first()) else { return None };
                let k = u32::try_from(*k).ok().filter(|k| *k < 256)?;
                if op == '>' {
                    let (_, high) = self.cut(a, k);
                    return Some(if high.is_empty() { known(0) } else { high });
                }
                let mut out = vec![(k, Part::Known(0))];
                out.extend(a.iter().cloned());
                Some(if k == 0 { a.clone() } else { out })
            }
            '+' | '*' => {
                let (a, b) = (self.whole(a)?, self.whole(b)?);
                let wide = if op == '+' { width(&a).max(width(&b)) + 1 } else { width(&a) + width(&b) };
                Some(self.worked(wide, format!("({} {} {})", shown(&a), op, shown(&b))))
            }
            _ => self.lanewise(op, a, b),
        }
    }

    fn lanewise(&mut self, op: char, a: &Lanes, b: &Lanes) -> Option<Lanes> {
        if op == '&' {
            for (x, mask) in [(a, b), (b, a)] {
                if let (1, Some((n, Part::Known(k)))) = (mask.len(), mask.first()) {
                    if *k == ones(*n) {
                        return Some(self.cut(x, *n).0);
                    }
                }
            }
        }
        let wide = width(a).max(width(b));
        let (a, b) = (Self::padded(a, wide), Self::padded(b, wide));
        // Where the pieces begin and end that nobody knows. Two of them that overlap are too much trouble.
        let edges = |lanes: &Lanes| {
            let mut at = 0;
            let mut out = Vec::new();
            for (n, p) in lanes {
                if let Part::Text(_) = p {
                    out.extend([at, at + n]);
                }
                at += n;
            }
            out
        };
        let mut all = edges(&a);
        all.extend(edges(&b));
        all.push(wide);
        all.sort();
        all.dedup();
        let split = |lanes: &Lanes| edges(lanes).chunks(2).any(|x| all.iter().any(|at| *at > x[0] && *at < x[1]));
        if split(&a) || split(&b) {
            let (a, b) = (self.whole(&a)?, self.whole(&b)?);
            return Some(self.worked(wide, format!("({} {} {})", shown(&a), op, shown(&b))));
        }
        let (mut a, mut b, mut at) = (a, b, 0);
        let mut out: Lanes = Vec::new();
        for end in all {
            let n = end - at;
            if n == 0 {
                continue;
            }
            at = end;
            let (x, more) = self.cut(&a, n);
            let (y, rest) = self.cut(&b, n);
            a = more;
            b = rest;
            let (x, y) = (single(&x)?, single(&y)?);
            let part = match (&x, &y) {
                (Part::Known(p), Part::Known(q)) => Part::Known(match op { '|' => p | q, '^' => p ^ q, _ => p & q }),
                (Part::Known(0), other) | (other, Part::Known(0)) => if op == '&' { Part::Known(0) } else { other.clone() },
                (Part::Known(k), other) | (other, Part::Known(k)) if op == '&' && *k == ones(n) => other.clone(),
                _ => {
                    let (x, y) = (vec![(n, x)], vec![(n, y)]);
                    self.worked(n, format!("({} {} {})", shown(&x), op, shown(&y))).remove(0).1
                }
            };
            out.push((n, part));
        }
        Some(out)
    }

    // ---- values ----

    // How many bits the items of this type have, and how many there are: `ArrayU324 = array("Array<u32, 4>", Rust::T::U32, 4)`.
    fn numbers(&self, t: &Node) -> Option<(String, u32, usize)> {
        let Node::Const(name) = t else { return None };
        let start = format!("{} = array(", name.strip_prefix("Rust::T::")?);
        let def = self.gen.type_defs.iter().find(|d| d.starts_with(&start))?;
        let end = def.strip_suffix(')')?;
        let (rest, count) = end.rsplit_once(", ")?;
        let (_, item) = rest.rsplit_once(", Rust::T::")?;
        let bits = match item {
            "U8" => 8,
            "U16" => 16,
            "U32" => 32,
            "U64" | "Usize" => 64,
            "U128" => 128,
            _ => return None,
        };
        let count: usize = count.parse().ok()?;
        if (1..=16).contains(&count) { Some((name.clone(), bits, count)) } else { None }
    }

    // As a list of `count` numbers.
    fn items(v: &Value, bits: u32, count: usize) -> Option<Vec<Value>> {
        match v {
            Value::Place(p) => Some((0..count).map(|i| Value::Bits(vec![(bits, Part::Text(format!("{}[{}]", p, i)))])).collect()),
            Value::List(all) if all.len() == count && all.iter().all(|x| matches!(x, Value::Bits(l) if width(l) <= bits)) => Some(all.clone()),
            _ => None,
        }
    }

    fn run(&mut self, n: usize, me: Option<Value>, args: Vec<Value>, depth: usize) -> Option<Value> {
        let body = self.body(n)?;
        if depth > DEEP || body.params.len() != args.len() {
            return None;
        }
        let mut env: HashMap<String, Value> = body.params.iter().cloned().zip(args).collect();
        if let Some(me) = me {
            env.insert("self".to_string(), me);
        }
        for (name, x) in &body.steps {
            let v = self.value(x, &env, depth)?;
            env.insert(name.clone(), v);
        }
        self.value(&body.result, &env, depth)
    }

    fn values(&mut self, all: &[Node], env: &HashMap<String, Value>, depth: usize) -> Option<Vec<Value>> {
        let mut out = Vec::new();
        for x in all {
            out.push(self.value(x, env, depth)?);
        }
        Some(out)
    }

    fn value(&mut self, x: &Node, env: &HashMap<String, Value>, depth: usize) -> Option<Value> {
        match x {
            Node::Int(n) => Some(Value::Bits(known(*n))),
            Node::Name(n) => match n.strip_prefix('@') {
                Some(field) => Self::field(env.get("self")?, field),
                None => env.get(n).cloned(),
            },
            Node::Const(_) => None,
            Node::List(all) => Some(Value::List(self.values(all, env, depth)?)),
            Node::Code(params, body) => {
                self.saved += 1;
                Some(Value::Code(params.clone(), body.clone(), Rc::new(env.clone())))
            }
            Node::At(list, index) => {
                if let Node::Const(class) = &**list {
                    return Some(Value::Made(class.clone(), self.values(index, env, depth)?));
                }
                let (Value::List(all), [Node::Int(i)]) = (self.value(list, env, depth)?, index.as_slice()) else { return None };
                all.get(usize::try_from(*i).ok()?).cloned()
            }
            Node::Op(op, a, b) => {
                let (Value::Bits(a), Value::Bits(b)) = (self.value(a, env, depth)?, self.value(b, env, depth)?) else { return None };
                self.op(*op, &a, &b).map(Value::Bits)
            }
            Node::Call(on, n, args) => {
                let me = match on.as_deref() {
                    None | Some(Node::Const(_)) => None,
                    Some(x) => Some(self.value(x, env, depth)?),
                };
                let args = self.values(args, env, depth)?;
                self.run(*n, me, args, depth + 1)
            }
            Node::Send(on, name, args) => self.send(on, name, args, env, depth),
        }
    }

    // What is in a struct's `_0`.
    fn field(v: &Value, name: &str) -> Option<Value> {
        match v {
            Value::Place(p) if p == "self" => Some(Value::Place(format!("@{}", name))),
            Value::Place(p) => Some(Value::Place(format!("{}.{}", p, name))),
            Value::Made(_, all) => all.get(name.strip_prefix('_')?.parse::<usize>().ok()?).cloned(),
            _ => None,
        }
    }

    fn send(&mut self, on: &Node, name: &str, args: &[Node], env: &HashMap<String, Value>, depth: usize) -> Option<Value> {
        if let (Node::Const(_), "make", [_, t, x]) = (on, name, args) {
            let (t, bits, count) = self.numbers(t)?;
            let x = self.value(x, env, depth)?;
            self.saved += 1;
            return Some(Value::Union(t, Self::items(&x, bits, count)?));
        }
        let on = self.value(on, env, depth)?;
        match (&on, name, args) {
            (Value::Code(params, body, made), "", _) => {
                if params.len() != args.len() {
                    return None;
                }
                let mut inner = (**made).clone();
                inner.extend(params.iter().cloned().zip(self.values(args, env, depth)?));
                self.value(body, &inner, depth + 1)
            }
            (Value::Union(have, all), "read", [t]) => {
                let (_, from, _) = self.numbers(&Node::Const(have.clone()))?;
                let (want, to, count) = self.numbers(t)?;
                if want == *have {
                    return Some(Value::List(all.clone()));
                }
                if from as usize * all.len() != to as usize * count {
                    return None;
                }
                let mut rest: Lanes = Vec::new();
                for x in all {
                    if let Value::Bits(l) = x {
                        rest.extend(Self::padded(l, from));
                    }
                }
                let mut out = Vec::new();
                for _ in 0..count {
                    let (low, high) = self.cut(&rest, to);
                    out.push(Value::Bits(low));
                    rest = high;
                }
                Some(Value::List(out))
            }
            // Everything here is a copy anyway; what it is a copy of cannot change before it is used.
            (Value::Place(_) | Value::List(_) | Value::Made(_, _), "deep_dup" | "flat_dup", []) => Some(on),
            (Value::Place(_) | Value::Made(_, _), _, []) if name.starts_with('_') => Self::field(&on, name),
            (Value::Bits(lanes), _, _) => {
                let (turns, bits) = match name.strip_prefix("as_u") {
                    Some(n) => (false, n),
                    None => (true, name.strip_prefix("rotl_u")?),
                };
                let bits: u32 = if bits == "size" { 64 } else { bits.parse().ok()? };
                if ![8, 16, 32, 64, 128].contains(&bits) {
                    return None;
                }
                if !turns {
                    return if args.is_empty() { Some(Value::Bits(self.cut(lanes, bits).0)) } else { None };
                }
                if width(lanes) > bits {
                    return None;
                }
                let (by, said) = match args {
                    [Node::Int(k)] => (i64::try_from(*k).ok()?, k.to_string()),
                    [Node::Const(k)] => (k.parse::<i64>().ok()?, k.clone()),
                    _ => return None,
                };
                let at = bits - by.rem_euclid(bits as i64) as u32;
                let lanes = Self::padded(lanes, bits);
                let mut sum = 0;
                if lanes.iter().any(|(n, _)| { sum += n; sum == at }) {
                    let (low, high) = self.cut(&lanes, at);
                    return Some(Value::Bits(high.into_iter().chain(low).collect()));
                }
                let all = self.whole(&lanes)?;
                Some(Value::Bits(self.worked(bits, format!("{}.{}({})", shown(&all), name, said))))
            }
            _ => None,
        }
    }

    // The Ruby that makes this, if it is all made here.
    fn text(&mut self, v: &Value) -> Option<String> {
        match v {
            Value::Bits(lanes) => {
                let all = self.whole(lanes)?;
                Some(shown(&all))
            }
            Value::List(all) => Some(format!("[{}]", self.texts(all)?)),
            Value::Made(class, all) => Some(format!("{}[{}]", class, self.texts(all)?)),
            _ => None,
        }
    }

    fn texts(&mut self, all: &[Value]) -> Option<String> {
        let mut out = Vec::new();
        for x in all {
            out.push(self.text(x)?);
        }
        Some(out.join(", "))
    }

    // ---- functions ----

    fn body(&mut self, n: usize) -> Option<Rc<Body>> {
        if let Some(known) = self.bodies.get(&n) {
            return known.clone();
        }
        let gen = self.gen;
        let text = &gen.instances[n].text;
        let body = if text.len() > LONG * 2 { None } else {
            let text = plain(text);
            Reader { text: &text, at: 0 }.body().map(Rc::new)
        };
        self.bodies.insert(n, body.clone());
        body
    }

    // Might there be something to gain? Then a union or a closure is in there somewhere.
    fn is_promising(&mut self, n: usize) -> bool {
        if let Some(yes) = self.promising.get(&n) {
            return *yes;
        }
        self.promising.insert(n, false); // in case it leads to itself
        let gen = self.gen;
        let text = &gen.instances[n].text;
        let near = text.contains(".make(") || text.contains(".(");
        let mut yes = near;
        if !near && text.len() <= LONG {
            yes = text.match_indices('\u{1}').any(|(i, _)| Reader { text, at: i }.number().is_some_and(|m| self.is_promising(m)));
        }
        yes = yes && self.body(n).is_some();
        self.promising.insert(n, yes);
        yes
    }

    // The call of a function around `at`, where its number is: from where to where it goes, and what may take its place.
    fn instead(&mut self, text: &str, at: usize) -> Option<(usize, usize, String)> {
        let n = Reader { text, at }.number()?;
        if !self.is_promising(n) {
            return None;
        }
        // What it is called on.
        let on: usize = if text[..at].ends_with('.') {
            text[..at].chars().rev().take_while(|c| c.is_ascii_alphanumeric() || ['_', ':', '@', '.', MARK, '\u{3}', '\u{2}'].contains(c) || *c >= FIRST_MARK).map(|c| c.len_utf8()).sum()
        } else {
            0
        };
        let from = at - on;
        if on > 0 && text[..from].ends_with([')', ']', '}', '"', '\u{7}', '\u{1}', '?', '!']) {
            return None;
        }
        let mut depth = 0;
        let mut to = at + text[at..].find('\u{2}')? + 1;
        if text[to..].starts_with('(') {
            for c in text[to..].chars() {
                to += c.len_utf8();
                depth += match c { '(' => 1, ')' => -1, '"' | '\'' => return None, _ => 0 };
                if depth == 0 {
                    break;
                }
            }
        }
        if [" {", " do", "{"].iter().any(|s| text[to..].starts_with(s)) {
            return None;
        }
        let call = plain(&text[from..to]);
        let mut r = Reader { text: &call, at: 0 };
        let node = r.expr(5)?;
        let Node::Call(on, _, args) = &node else { return None };
        if r.at != call.len() {
            return None;
        }
        // What is given to it has to be there already, and stay what it is.
        let place = |x: &Node| Self::place(x).map(Value::Place);
        let me = match on.as_deref() {
            None | Some(Node::Const(_)) => None,
            Some(x) => Some(place(x)?),
        };
        let mut given = Vec::new();
        for x in args {
            given.push(match x {
                Node::Code(params, body) => Value::Code(params.clone(), body.clone(), Rc::new(HashMap::new())),
                _ => place(x)?,
            });
        }
        self.saved = 0;
        self.pieces.clear();
        let v = self.run(n, me, given, 0)?;
        if self.saved == 0 || !matches!(v, Value::Made(_, _) | Value::List(_)) {
            return None;
        }
        let out = self.text(&v)?;
        if out.len() > LONG || !self.is_thrifty(&out) { None } else { Some((from, to, out)) }
    }

    // `x`, `self`, `@x`, `x._0`: nothing happens where these are read.
    fn place(x: &Node) -> Option<String> {
        match x {
            Node::Name(n) => Some(n.clone()),
            Node::Send(x, name, args) if args.is_empty() && name.starts_with('_') => Some(format!("{}.{}", Self::place(x)?, name)),
            _ => None,
        }
    }

    // Is everything that takes work done only once, or as often as it was before?
    fn is_thrifty(&self, text: &str) -> bool {
        self.pieces.iter().all(|p| text.matches(p.as_str()).count() <= self.pieces.iter().filter(|q| *q == p).count())
    }
}

fn shown(lanes: &Lanes) -> String {
    match &lanes[0].1 {
        Part::Known(n) => n.to_string(),
        Part::Text(t) => t.clone(),
    }
}

impl Gen {
    pub fn melt(&mut self) {
        let mut changes: Vec<(usize, String)> = Vec::new();
        let mut melt = Melt { gen: &*self, bodies: HashMap::new(), promising: HashMap::new(), pieces: Vec::new(), saved: 0 };
        for (i, x) in self.instances.iter().enumerate() {
            let mut out = String::new();
            let mut done = 0;
            let head = x.text.find('\n').unwrap_or(0);
            for (at, _) in x.text.match_indices('\u{1}') {
                if at < head || at < done {
                    continue;
                }
                if let Some((from, to, instead)) = melt.instead(&x.text, at) {
                    if from >= done {
                        out.push_str(&x.text[done..from]);
                        out.push_str(&instead);
                        done = to;
                    }
                }
            }
            if done > 0 {
                changes.push((i, out + &x.text[done..]));
            }
        }
        for (i, text) in changes {
            self.instances[i].text = text;
        }
    }
}
