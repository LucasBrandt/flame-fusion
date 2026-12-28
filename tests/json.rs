use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fmt::{self, Debug, Display, Write as _};
use std::ops::{BitOr, Deref, DerefMut, Not, RangeInclusive, Shl};
use std::rc::Rc;
use std::str::FromStr;

// Deref, AsRef, Borrow
struct Meters(Vec<f64>);
impl Deref for Meters {
    type Target = Vec<f64>;
    fn deref(&self) -> &Vec<f64> {
        &self.0
    }
}
impl DerefMut for Meters {
    fn deref_mut(&mut self) -> &mut Vec<f64> {
        &mut self.0
    }
}
struct Score(u32);
impl Deref for Score {
    type Target = u32;
    fn deref(&self) -> &u32 {
        &self.0
    }
}
impl DerefMut for Score {
    fn deref_mut(&mut self) -> &mut u32 {
        &mut self.0
    }
}

// Iterator with double-ended, custom adapters
struct Countdown {
    lo: u32,
    hi: u32,
}
impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.lo < self.hi {
            self.lo += 1;
            Some(self.lo)
        } else {
            None
        }
    }
}
impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.lo < self.hi {
            self.hi -= 1;
            Some(self.hi + 1)
        } else {
            None
        }
    }
}
struct Pairs<I: Iterator> {
    it: I,
}
impl<I: Iterator> Iterator for Pairs<I> {
    type Item = (I::Item, I::Item);
    fn next(&mut self) -> Option<Self::Item> {
        let a = self.it.next()?;
        let b = self.it.next()?;
        Some((a, b))
    }
}
trait PairsExt: Iterator + Sized {
    fn pairs(self) -> Pairs<Self> {
        Pairs { it: self }
    }
}
impl<I: Iterator> PairsExt for I {}
struct Bag {
    items: Vec<String>,
}
impl<'a> IntoIterator for &'a Bag {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}
impl FromIterator<String> for Bag {
    fn from_iter<T: IntoIterator<Item = String>>(it: T) -> Self {
        Bag {
            items: it.into_iter().collect(),
        }
    }
}
impl Extend<String> for Bag {
    fn extend<T: IntoIterator<Item = String>>(&mut self, it: T) {
        for s in it {
            self.items.push(s);
        }
    }
}

// trait with default static, supertraits, generic method, assoc const default
trait Plugin: Debug {
    const VERSION: u32 = 1;
    fn id() -> String
    where
        Self: Sized,
    {
        format!("plugin-v{}", Self::VERSION)
    }
    fn run(&mut self, input: &str) -> String;
    fn twice(&mut self, input: &str) -> String {
        let a = self.run(input);
        self.run(&a)
    }
}
#[derive(Debug)]
struct Shout;
#[derive(Debug, Default)]
struct Numbered {
    n: usize,
}
impl Plugin for Shout {
    fn run(&mut self, i: &str) -> String {
        i.to_uppercase() + "!"
    }
}
impl Plugin for Numbered {
    const VERSION: u32 = 7;
    fn run(&mut self, i: &str) -> String {
        self.n += 1;
        format!("{}:{}", self.n, i)
    }
}

// enum with everything
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}
impl Json {
    fn parse(s: &str) -> Result<Json, String> {
        let cs: Vec<char> = s.chars().collect();
        let mut p = P { cs: &cs, i: 0 };
        let v = p.value()?;
        p.ws();
        if p.i != cs.len() {
            return Err(format!("trailing at {}", p.i));
        }
        Ok(v)
    }
    fn depth(&self) -> usize {
        match self {
            Json::Arr(v) => 1 + v.iter().map(Json::depth).max().unwrap_or(0),
            Json::Obj(m) => 1 + m.values().map(|v| v.depth()).max().unwrap_or(0),
            _ => 0,
        }
    }
}
impl Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(b) => write!(f, "{b}"),
            Json::Num(n) => write!(f, "{n}"),
            Json::Str(s) => write!(f, "{s:?}"),
            Json::Arr(v) => {
                f.write_char('[')?;
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{x}")?;
                }
                f.write_char(']')
            }
            Json::Obj(m) => {
                write!(f, "{{")?;
                let mut first = true;
                for (k, v) in m {
                    if !std::mem::replace(&mut first, false) {
                        write!(f, ",")?;
                    }
                    write!(f, "\"{k}\":{v}")?;
                }
                write!(f, "}}")
            }
        }
    }
}
struct P<'a> {
    cs: &'a [char],
    i: usize,
}
impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.cs.len() && self.cs[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: char) -> Result<(), String> {
        self.ws();
        match self.cs.get(self.i) {
            Some(&d) if d == c => {
                self.i += 1;
                Ok(())
            }
            other => Err(format!("expected {c:?} got {other:?} at {}", self.i)),
        }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.cs.get(self.i).copied() {
            None => Err("eof".into()),
            Some('n') => self.word("null", Json::Null),
            Some('t') => self.word("true", Json::Bool(true)),
            Some('f') => self.word("false", Json::Bool(false)),
            Some('"') => Ok(Json::Str(self.string()?)),
            Some('[') => {
                self.i += 1;
                let mut out = vec![];
                loop {
                    self.ws();
                    if self.cs.get(self.i) == Some(&']') {
                        self.i += 1;
                        break;
                    }
                    if !out.is_empty() {
                        self.eat(',')?;
                    }
                    out.push(self.value()?);
                }
                Ok(Json::Arr(out))
            }
            Some('{') => {
                self.i += 1;
                let mut m = BTreeMap::new();
                loop {
                    self.ws();
                    if self.cs.get(self.i) == Some(&'}') {
                        self.i += 1;
                        break;
                    }
                    if !m.is_empty() {
                        self.eat(',')?;
                        self.ws();
                    }
                    let k = self.string()?;
                    self.eat(':')?;
                    let v = self.value()?;
                    m.insert(k, v);
                }
                Ok(Json::Obj(m))
            }
            Some(c) if c == '-' || c.is_ascii_digit() => {
                let s = self.i;
                while self.i < self.cs.len() && matches!(self.cs[self.i], '-' | '+' | '.' | 'e' | '0'..='9') {
                    self.i += 1;
                }
                let t: String = self.cs[s..self.i].iter().collect();
                t.parse().map(Json::Num).map_err(|e| format!("{t}: {e}"))
            }
            Some(c) => Err(format!("unexpected {c}")),
        }
    }
    fn word(&mut self, w: &str, v: Json) -> Result<Json, String> {
        for c in w.chars() {
            self.eat(c)?;
        }
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        self.eat('"')?;
        let mut s = String::new();
        while let Some(&c) = self.cs.get(self.i) {
            self.i += 1;
            match c {
                '"' => return Ok(s),
                '\\' => {
                    let e = self.cs[self.i];
                    self.i += 1;
                    s.push(match e {
                        'n' => '\n',
                        't' => '\t',
                        o => o,
                    });
                }
                _ => s.push(c),
            }
        }
        Err("unterminated".into())
    }
}
impl FromStr for Json {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Json::parse(s)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Flags(u8);
impl BitOr for Flags {
    type Output = Flags;
    fn bitor(self, o: Flags) -> Flags {
        Flags(self.0 | o.0)
    }
}
impl Not for Flags {
    type Output = Flags;
    fn not(self) -> Flags {
        Flags(!self.0)
    }
}
impl Shl<u32> for Flags {
    type Output = Flags;
    fn shl(self, n: u32) -> Flags {
        Flags(self.0 << n)
    }
}
impl<'a> std::ops::Add<&'a Flags> for &'a Flags {
    type Output = u32;
    fn add(self, o: &Flags) -> u32 {
        self.0 as u32 + o.0 as u32
    }
}
fn grid_path(g: &[Vec<u8>]) -> Option<usize> {
    let (h, w) = (g.len(), g[0].len());
    let mut seen = vec![vec![false; w]; h];
    let mut q = VecDeque::from([(0usize, 0usize, 0usize)]);
    seen[0][0] = true;
    while let Some((r, c, d)) = q.pop_front() {
        if (r, c) == (h - 1, w - 1) {
            return Some(d);
        }
        for (dr, dc) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            if nr < 0 || nc < 0 || nr >= h as i32 || nc >= w as i32 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if g[nr][nc] == b'#' || std::mem::replace(&mut seen[nr][nc], true) {
                continue;
            }
            q.push_back((nr, nc, d + 1));
        }
    }
    None
}
fn in_range(r: &RangeInclusive<i32>, x: i32) -> bool {
    r.contains(&x)
}
fn curry(a: i32) -> impl Fn(i32) -> Box<dyn Fn(i32) -> i32> {
    move |b| Box::new(move |c| a * 100 + b * 10 + c)
}
fn main() {
    let mut m = Meters(vec![1.5, 2.5]);
    m.push(3.0);
    m[0] = 9.0;
    println!("{} {:?} {}", m.len(), m.iter().sum::<f64>(), m.first().unwrap());
    let mut s = Score(5);
    *s += 10;
    println!("{} {}", *s, s.pow(2));
    println!(
        "{:?} {:?}",
        Countdown { lo: 0, hi: 5 }.rev().collect::<Vec<_>>(),
        Countdown { lo: 0, hi: 6 }.pairs().collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        "abcd"
            .chars()
            .pairs()
            .map(|(a, b)| format!("{b}{a}"))
            .collect::<String>()
    );
    let mut b: Bag = ["x", "y"].iter().map(|s| s.to_string()).collect();
    b.extend(vec!["z".to_string()]);
    for s in &b {
        print!("{s} ");
    }
    println!();
    let mut ps: Vec<Box<dyn FnMut(&str) -> String>> = Vec::new();
    let mut sh = Shout;
    let mut nu = Numbered::default();
    println!("{} {} {:?}", sh.twice("a"), nu.twice("b"), nu);
    ps.push(Box::new(move |s| sh.run(s)));
    ps.push(Box::new(move |s| nu.run(s)));
    println!("{:?}", ps.iter_mut().map(|p| p("q")).collect::<Vec<_>>());
    println!("{} {}", Shout::id(), Numbered::id());
    let j: Json = r#" {"a": [1, 2.5, -3e2, []], "b\n": {"c": null, "d": true}, "s": "q\"x"} "#
        .parse()
        .unwrap();
    println!("{j} {}", j.depth());
    if let Json::Obj(m) = &j {
        println!("{:?}", m["a"]);
    }
    for bad in ["[1", "{\"a\" 1}", "tru", "[1] x", "1.2.3"] {
        println!("{:?}", bad.parse::<Json>());
    }
    let f = Flags(1) | Flags(4);
    println!("{:?} {:?} {:?} {}", f, !f, f << 1, &f + &f);
    println!(
        "{:?}",
        grid_path(
            &["..#", "#..", "..."]
                .iter()
                .map(|r| r.bytes().collect())
                .collect::<Vec<_>>()
        )
    );
    println!("{} {}", in_range(&(1..=5), 5), curry(1)(2)(3));
    let text = "b a c a b a";
    let mut cnt: HashMap<char, Vec<usize>> = HashMap::new();
    for (i, c) in text.char_indices().filter(|(_, c)| *c != ' ') {
        cnt.entry(c).or_default().push(i);
    }
    let mut v: Vec<_> = cnt.iter().collect();
    v.sort_by(|(a, x), (b, y)| y.len().cmp(&x.len()).then_with(|| a.cmp(b)));
    println!("{v:?}");
    let rc: Rc<str> = Rc::from("shared");
    let words: BTreeSet<&str> = text.split(' ').collect();
    println!("{} {:?} {:?}", rc, words, words.range("b"..).collect::<Vec<_>>());
    let r = 'outer: {
        if words.len() > 2 {
            break 'outer "many";
        }
        "few"
    };
    println!("{r}");
    let mut out = String::new();
    write!(out, "{:04}|{:<4}|{:>+4}", 7, "ab", 3).unwrap();
    writeln!(out).unwrap();
    print!("{out}");
    let (mut x, mut y) = (1, 2);
    (x, y) = (y, x + y);
    [x, y] = [y, x];
    println!("{x} {y}");
    let t @ (a, _) = (1, 2);
    println!("{t:?} {a}");
    let v2 = vec![3, 1, 2];
    let mut sorted = v2.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    println!(
        "{:?} {:?}",
        sorted,
        v2.iter()
            .scan(0, |acc, x| {
                *acc += x;
                Some(*acc)
            })
            .collect::<Vec<_>>()
    );
    let (q, w): (Vec<i32>, Vec<char>) = vec![(1, 'a'), (2, 'b')].into_iter().unzip();
    println!("{q:?} {w:?}");
    println!(
        "{:?}",
        v2.iter()
            .map(|x| x * 2)
            .rev()
            .skip_while(|x| *x > 3)
            .collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        "one,two;three".split([',', ';']).collect::<Vec<_>>(),
        "k=v=w".rsplit_once('=')
    );
    println!("{:?}", i32::from_str("12x").map_err(|e| e.to_string()));
    match (3, "x") {
        (n @ 1..=5, s) if s.len() == 1 => println!("{n}{s}"),
        _ => {}
    }
    let nested: Result<i32, i32> = Err(4);
    let (Ok(n) | Err(n)) = nested;
    println!("{n}");
}
