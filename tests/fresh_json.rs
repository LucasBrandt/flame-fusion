use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: u32,
    pub column: u32,
    pub kind: ErrorKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Eof,
    Unexpected(u8),
    BadNumber,
    BadEscape,
    TooDeep,
    Trailing,
}

struct Parser<'a> {
    input: &'a [u8],
    text: &'a str,
    pos: usize,
    depth: u8,
}

type Result<T> = std::result::Result<T, ErrorKind>;

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }
    fn bump(&mut self) -> Result<u8> {
        let b = self.peek().ok_or(ErrorKind::Eof)?;
        self.pos += 1;
        Ok(b)
    }
    fn space(&mut self) {
        while let Some(b' ' | b'\n' | b'\t' | b'\r') = self.peek() {
            self.pos += 1;
        }
    }
    fn expect(&mut self, lit: &str, value: Json) -> Result<Json> {
        for &b in lit.as_bytes() {
            match self.bump()? {
                c if c == b => (),
                c => {
                    self.pos -= 1;
                    return Err(ErrorKind::Unexpected(c));
                }
            }
        }
        Ok(value)
    }
    fn nested<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.depth += 1;
        if self.depth > 20 {
            return Err(ErrorKind::TooDeep);
        }
        let r = f(self);
        self.depth -= 1;
        r
    }
    fn value(&mut self) -> Result<Json> {
        self.space();
        let v = match self.peek().ok_or(ErrorKind::Eof)? {
            b'n' => self.expect("null", Json::Null)?,
            b't' => self.expect("true", Json::Bool(true))?,
            b'f' => self.expect("false", Json::Bool(false))?,
            b'"' => Json::String(self.string()?.into_owned()),
            b'-' | b'0'..=b'9' => self.number()?,
            b'[' => self.nested(|p| {
                let mut items = Vec::new();
                p.sequence(b']', |p| Ok(items.push(p.value()?)))?;
                Ok(Json::Array(items))
            })?,
            b'{' => self.nested(|p| {
                let mut map = BTreeMap::new();
                p.sequence(b'}', |p| {
                    let key = p.string()?.into_owned();
                    p.space();
                    p.expect(":", Json::Null)?;
                    map.insert(key, p.value()?);
                    Ok(())
                })?;
                Ok(Json::Object(map))
            })?,
            c => return Err(ErrorKind::Unexpected(c)),
        };
        self.space();
        Ok(v)
    }
    fn sequence(&mut self, close: u8, mut item: impl FnMut(&mut Self) -> Result<()>) -> Result<()> {
        self.pos += 1;
        self.space();
        if self.peek() == Some(close) {
            self.pos += 1;
            return Ok(());
        }
        loop {
            self.space();
            item(self)?;
            self.space();
            match self.bump()? {
                b',' => continue,
                c if c == close => return Ok(()),
                c => {
                    self.pos -= 1;
                    return Err(ErrorKind::Unexpected(c));
                }
            }
        }
    }
    fn number(&mut self) -> Result<Json> {
        let start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) {
            self.pos += 1;
        }
        self.text[start..self.pos].parse().map(Json::Number).map_err(|_| {
            self.pos = start;
            ErrorKind::BadNumber
        })
    }
    fn hex4(&mut self) -> Result<u16> {
        (0..4).try_fold(0, |acc, _| {
            let d = (self.bump()? as char).to_digit(16).ok_or(ErrorKind::BadEscape)?;
            Ok(acc << 4 | d as u16)
        })
    }
    fn string(&mut self) -> Result<Cow<'a, str>> {
        match self.bump()? {
            b'"' => {}
            c => return Err(ErrorKind::Unexpected(c)),
        }
        let start = self.pos;
        while !matches!(self.peek().ok_or(ErrorKind::Eof)?, b'"' | b'\\') {
            self.pos += 1;
        }
        let mut out = Cow::Borrowed(&self.text[start..self.pos]);
        loop {
            match self.bump()? {
                b'"' => return Ok(out),
                b'\\' => {
                    let c = match self.bump()? {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let hi = self.hex4()?;
                            if (0xD800..0xDC00).contains(&hi) {
                                self.expect("\\u", Json::Null).map_err(|_| ErrorKind::BadEscape)?;
                                let lo = self.hex4()?;
                                char::decode_utf16([hi, lo]).next().unwrap().map_err(|_| ErrorKind::BadEscape)?
                            } else {
                                char::from_u32(hi.into()).ok_or(ErrorKind::BadEscape)?
                            }
                        }
                        c @ (b'"' | b'\\' | b'/') => c.into(),
                        _ => return Err(ErrorKind::BadEscape),
                    };
                    out.to_mut().push(c);
                }
                _ => {
                    let from = self.pos - 1;
                    while self.peek().is_some_and(|b| b != b'"' && b != b'\\') {
                        self.pos += 1;
                    }
                    out += &self.text[from..self.pos];
                }
            }
        }
    }
}

impl std::str::FromStr for Json {
    type Err = ParseError;
    fn from_str(s: &str) -> std::result::Result<Json, ParseError> {
        let mut p = Parser { input: s.as_bytes(), text: s, pos: 0, depth: 0 };
        p.value().and_then(|v| if p.pos == s.len() { Ok(v) } else { Err(ErrorKind::Trailing) }).map_err(|kind| {
            let before = &s.as_bytes()[..p.pos];
            let line = before.iter().filter(|&&b| b == b'\n').count() as u32 + 1;
            let column = before.iter().rev().take_while(|b| **b != b'\n').count() as u32 + 1;
            ParseError { line, column, kind }
        })
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn indent(f: &mut fmt::Formatter<'_>, level: usize) -> fmt::Result {
            if f.alternate() { write!(f, "\n{:1$}", "", level * 2) } else { Ok(()) }
        }
        fn quoted(f: &mut fmt::Formatter<'_>, s: &str) -> fmt::Result {
            f.write_char('"')?;
            for c in s.chars() {
                match c {
                    '"' | '\\' => write!(f, "\\{c}")?,
                    '\n' => f.write_str("\\n")?,
                    c if (c as u32) < 0x20 => write!(f, "\\u{:04x}", c as u32)?,
                    c => f.write_char(c)?,
                }
            }
            f.write_char('"')
        }
        fn go(j: &Json, f: &mut fmt::Formatter<'_>, level: usize) -> fmt::Result {
            match j {
                Json::Null => f.write_str("null"),
                Json::Bool(b) => write!(f, "{b}"),
                Json::Number(n) => write!(f, "{n}"),
                Json::String(s) => quoted(f, s),
                Json::Array(a) if a.is_empty() => f.write_str("[]"),
                Json::Array(a) => {
                    f.write_char('[')?;
                    for (i, x) in a.iter().enumerate() {
                        if i > 0 {
                            f.write_char(',')?;
                        }
                        indent(f, level + 1)?;
                        go(x, f, level + 1)?;
                    }
                    indent(f, level)?;
                    f.write_char(']')
                }
                Json::Object(m) => {
                    f.write_char('{')?;
                    let mut sep = "";
                    for (k, v) in m {
                        f.write_str(sep)?;
                        sep = ",";
                        indent(f, level + 1)?;
                        quoted(f, k)?;
                        f.write_str(if f.alternate() { ": " } else { ":" })?;
                        go(v, f, level + 1)?;
                    }
                    if !m.is_empty() {
                        indent(f, level)?;
                    }
                    f.write_char('}')
                }
            }
        }
        go(self, f, 0)
    }
}

impl Index<&str> for Json {
    type Output = Json;
    fn index(&self, key: &str) -> &Json {
        static NULL: Json = Json::Null;
        match self {
            Json::Object(m) => m.get(key).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
}
impl IndexMut<&str> for Json {
    fn index_mut(&mut self, key: &str) -> &mut Json {
        if *self == Json::Null {
            *self = Json::Object(BTreeMap::new());
        }
        let Json::Object(m) = self else { panic!("cannot index {self} with {key:?}") };
        m.entry(key.to_string()).or_insert(Json::Null)
    }
}
impl Index<usize> for Json {
    type Output = Json;
    fn index(&self, ix: usize) -> &Json {
        let Self::Array(a) = self else { panic!("not an array") };
        &a[ix]
    }
}

impl<T: Into<Json>> From<Vec<T>> for Json {
    fn from(v: Vec<T>) -> Self {
        Json::Array(v.into_iter().map(Into::into).collect())
    }
}
impl From<f64> for Json {
    fn from(n: f64) -> Self {
        Json::Number(n)
    }
}
impl From<&str> for Json {
    fn from(s: &str) -> Self {
        Json::String(s.into())
    }
}
impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(o: Option<T>) -> Self {
        o.map_or(Json::Null, T::into)
    }
}

fn main() {
    let text = r#" {"name": "Verne \u00e9\ud83d\ude00", "list": [1, -2.5, 1e3, [], {}],
        "deep": {"a": {"b": [true, false, null]}}, "esc": "tab\t\"q\" \/ end", "": 0.1} "#;
    let j: Json = text.parse().unwrap();
    println!("{j}");
    println!("{j:#}");
    println!("{} {} {}", j["list"][1], j["deep"]["a"]["b"][0], j["no"]["way"]);
    assert_eq!(j.to_string().parse::<Json>().as_ref(), Ok(&j));
    for bad in ["", "[1, 2", "{\"a\" 1}", "[1,]", "\"\\x\"", "nul", "1 2", "{\n  \"k\": -\n}", "\"\\ud800x\"", "tru\u{e9}"] {
        let e = bad.parse::<Json>().unwrap_err();
        println!("{bad:?}: {}:{} {:?}", e.line, e.column, e.kind);
    }
    println!("{:?}", "[".repeat(50).parse::<Json>().map_err(|e| (e.column, e.kind)));
    let mut new = Json::Null;
    new["x"]["y"] = vec![1.0, 2.5].into();
    new["opt"] = None::<f64>.into();
    new["names"] = vec![Some("a\u{1}"), None].into();
    println!("{new}");
    println!("{new:?}");
}
