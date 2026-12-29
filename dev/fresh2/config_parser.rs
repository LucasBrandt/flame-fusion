//! A small TOML-like configuration language with precise, caret style error messages.

use std::collections::BTreeMap;
use std::fmt;
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    start: usize,
    end: usize,
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

impl Value {
    fn type_name(&self) -> &'static str {
        match self {
            Value::Str(_) => "string",
            Value::Int(_) => "integer",
            Value::Float(_) => "float",
            Value::Bool(_) => "boolean",
            Value::Array(_) => "array",
            Value::Table(_) => "table",
        }
    }

    fn get(&self, path: &str) -> Option<&Value> {
        path.split('.').try_fold(self, |v, key| match v {
            Value::Table(t) => t.get(key),
            Value::Array(a) => key.parse::<usize>().ok().and_then(|i| a.get(i)),
            _ => None,
        })
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Str(s) => write!(f, "{s:?}"),
            Value::Int(i) => write!(f, "{i}"),
            Value::Float(x) => write!(f, "{x:?}"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Array(items) => {
                f.write_str("[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    fmt::Display::fmt(item, f)?;
                }
                f.write_str("]")
            }
            Value::Table(t) => {
                write!(f, "{{")?;
                let mut sep = " ";
                for (k, v) in t {
                    write!(f, "{sep}{k} = {v}")?;
                    sep = ", ";
                }
                write!(f, " }}")
            }
        }
    }
}

macro_rules! from_value {
    ($($t:ty => $variant:ident($x:ident) $conv:expr),+ $(,)?) => {$(
        impl<'v> TryFrom<&'v Value> for $t {
            type Error = String;
            fn try_from(v: &'v Value) -> Result<Self, String> {
                match v {
                    Value::$variant($x) => $conv,
                    other => Err(format!("expected {}, found {}", stringify!($variant).to_lowercase(), other.type_name())),
                }
            }
        }
    )+};
}

from_value! {
    i64 => Int(x) Ok(*x),
    bool => Bool(x) Ok(*x),
    &'v str => Str(x) Ok(x.as_str()),
    u16 => Int(x) u16::try_from(*x).map_err(|e| format!("{x}: {e}")),
    Vec<String> => Array(x) x.iter().map(|v| <&str>::try_from(v).map(str::to_string)).collect(),
}

#[derive(Debug)]
struct Diagnostic {
    message: String,
    span: Span,
    note: Option<(String, Span)>,
    help: Option<String>,
}

impl Diagnostic {
    fn new(message: impl Into<String>, span: Span) -> Self {
        Diagnostic { message: message.into(), span, note: None, help: None }
    }
    fn note(mut self, text: impl Into<String>, span: Span) -> Self {
        self.note = Some((text.into(), span));
        self
    }
    fn help(mut self, text: &str) -> Self {
        self.help = Some(text.to_string());
        self
    }

    fn render(&self, file: &str, src: &str) -> String {
        let mut out = format!("error: {}\n", self.message);
        let mut section = |span: Span, label: &str, mark: char| {
            let line_start = src[..span.start].rfind('\n').map_or(0, |i| i + 1);
            let line_no = src[..span.start].matches('\n').count() + 1;
            let line = src[line_start..].lines().next().unwrap_or("");
            let col = src[line_start..span.start].chars().count();
            let len = src[span.start..span.end.max(span.start)].chars().take_while(|&c| c != '\n').count().max(1);
            let gutter = line_no.to_string().len();
            out += &format!("{:gutter$}--> {file}:{line_no}:{}\n", "", col + 1);
            out += &format!("{:gutter$} |\n{line_no} | {}\n", "", line.replace('\t', " "));
            out += &format!("{:gutter$} | {}{} {label}", "", " ".repeat(col), mark.to_string().repeat(len));
            out.truncate(out.trim_end().len());
            out.push('\n');
        };
        section(self.span, "", '^');
        if let Some((text, span)) = &self.note {
            section(*span, text, '-');
        }
        if let Some(h) = &self.help {
            out += &format!("  = help: {h}\n");
        }
        out
    }
}

type Result<T, E = Diagnostic> = std::result::Result<T, E>;

struct Parser<'s> {
    src: &'s str,
    pos: usize,
    defined: BTreeMap<String, Span>,
}

impl<'s> Parser<'s> {
    fn new(src: &'s str) -> Self {
        Self { src, pos: 0, defined: BTreeMap::new() }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn eat(&mut self, c: char) -> bool {
        let hit = self.peek() == Some(c);
        if hit {
            self.pos += c.len_utf8();
        }
        hit
    }

    fn here(&self) -> Span {
        Span { start: self.pos, end: self.pos + self.peek().map_or(0, char::len_utf8) }
    }

    fn take_while(&mut self, f: impl Fn(char) -> bool) -> &'s str {
        let rest = &self.src[self.pos..];
        let len = rest.find(|c| !f(c)).unwrap_or(rest.len());
        self.pos += len;
        &rest[..len]
    }

    fn skip(&mut self, newlines: bool) {
        loop {
            self.take_while(|c| c == ' ' || c == '\t' || (newlines && (c == '\n' || c == '\r')));
            if self.peek() == Some('#') {
                self.take_while(|c| c != '\n');
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, want: char, what: &str) -> Result<()> {
        if self.eat(want) {
            return Ok(());
        }
        let found = match self.peek() {
            None => "end of file".to_string(),
            Some('\n') => "end of line".to_string(),
            Some(c) => format!("`{c}`"),
        };
        Err(Diagnostic::new(format!("expected `{want}` {what}, found {found}"), self.here()))
    }

    fn key(&mut self) -> Result<(Vec<String>, Span)> {
        let start = self.pos;
        let mut parts = Vec::new();
        loop {
            let part = if self.peek() == Some('"') {
                self.string()?
            } else {
                self.take_while(|c| c.is_alphanumeric() || c == '_' || c == '-').to_string()
            };
            if part.is_empty() {
                return Err(Diagnostic::new("expected a key", self.here()));
            }
            parts.push(part);
            if !self.eat('.') {
                return Ok((parts, Span { start, end: self.pos }));
            }
        }
    }

    fn string(&mut self) -> Result<String> {
        let open = self.here();
        self.pos += 1;
        let mut s = String::new();
        loop {
            let at = self.pos;
            match self.bump() {
                Some('"') => return Ok(s),
                None | Some('\n') => {
                    return Err(Diagnostic::new("unterminated string", Span { start: at, end: at })
                        .note("the string starts here", open));
                }
                Some('\\') => s.push(match self.bump() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some(c @ ('"' | '\\')) => c,
                    Some('u') => {
                        let hex = self.src.get(self.pos..self.pos + 4).unwrap_or("");
                        let c = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
                        self.pos += hex.len();
                        c.ok_or_else(|| Diagnostic::new("invalid unicode escape", Span { start: at, end: self.pos }))?
                    }
                    _ => {
                        return Err(Diagnostic::new("unknown escape", Span { start: at, end: self.pos })
                            .help("only \\n, \\t, \\\", \\\\ and \\uXXXX are known"));
                    }
                }),
                Some(c) => s.push(c),
            }
        }
    }

    fn value(&mut self) -> Result<Value> {
        let start = self.pos;
        match self.peek() {
            Some('"') => self.string().map(Value::Str),
            Some('[') => {
                self.pos += 1;
                let mut items: Vec<Value> = vec![];
                loop {
                    self.skip(true);
                    if self.eat(']') {
                        return Ok(Value::Array(items));
                    }
                    let from = self.pos;
                    let v = self.value()?;
                    if let Some(first) = items.first().filter(|f| f.type_name() != v.type_name()) {
                        return Err(Diagnostic::new(
                            format!("mixed array: {} among {}s", v.type_name(), first.type_name()),
                            Span { start: from, end: self.pos },
                        ));
                    }
                    items.push(v);
                    self.skip(true);
                    if !self.eat(',') {
                        self.expect(']', "or `,` in array")?;
                        return Ok(Value::Array(items));
                    }
                }
            }
            Some(c) if c.is_ascii_digit() || c == '-' || c == '+' => {
                let word = self.take_while(|c| c.is_ascii_alphanumeric() || "+-._".contains(c));
                let span = Span { start, end: self.pos };
                let clean = word.replace('_', "");
                let int = match clean.strip_prefix("0x") {
                    Some(hex) => i64::from_str_radix(hex, 16),
                    None => clean.parse(),
                };
                match int {
                    Ok(i) => Ok(Value::Int(i)),
                    Err(e) if *e.kind() == std::num::IntErrorKind::PosOverflow => {
                        Err(Diagnostic::new("integer does not fit in 64 bits", span))
                    }
                    Err(_) => clean
                        .parse::<f64>()
                        .map(Value::Float)
                        .map_err(|e| Diagnostic::new(format!("bad number `{word}`: {e}"), span)),
                }
            }
            _ => match self.take_while(char::is_alphanumeric) {
                "true" => Ok(Value::Bool(true)),
                "false" => Ok(Value::Bool(false)),
                "" => Err(Diagnostic::new("expected a value", self.here())),
                word => Err(Diagnostic::new(format!("unknown word `{word}`"), Span { start, end: self.pos })
                    .help("strings need double quotes")),
            },
        }
    }

    fn document(mut self) -> Result<Value> {
        let mut root = BTreeMap::new();
        let mut section: Vec<String> = Vec::new();
        loop {
            self.skip(true);
            if self.peek().is_none() {
                return Ok(Value::Table(root));
            }
            if self.eat('[') {
                let (path, span) = self.key()?;
                self.expect(']', "after section name")?;
                self.define(&path, span)?;
                table_at(&mut root, &path).map_err(|m| Diagnostic::new(m, span))?;
                section = path;
            } else {
                let (key, span) = self.key()?;
                self.skip(false);
                self.expect('=', "after key")?;
                self.skip(false);
                let value = self.value()?;
                let mut path = section.clone();
                path.extend(key);
                self.define(&path, span)?;
                let (last, dirs) = path.split_last().unwrap();
                let table = table_at(&mut root, dirs).map_err(|m| Diagnostic::new(m, span))?;
                table.insert(last.clone(), value);
            }
            self.skip(false);
            if !matches!(self.peek(), None | Some('\n' | '\r')) {
                return Err(Diagnostic::new("expected end of line", self.here()));
            }
        }
    }

    fn define(&mut self, path: &[String], span: Span) -> Result<()> {
        match self.defined.insert(path.join("."), span) {
            Some(first) => Err(Diagnostic::new(format!("`{}` is defined twice", path.join(".")), span)
                .note("first defined here", first)),
            None => Ok(()),
        }
    }
}

fn table_at<'t>(root: &'t mut BTreeMap<String, Value>, path: &[String]) -> Result<&'t mut BTreeMap<String, Value>, String> {
    let mut cur = root;
    for key in path {
        let slot = cur.entry(key.clone()).or_insert_with(|| Value::Table(BTreeMap::new()));
        cur = match slot {
            Value::Table(t) => t,
            other => return Err(format!("`{key}` is already a {}", other.type_name())),
        };
    }
    Ok(cur)
}

const GOOD: &str = r#"
# server settings
title = "demo \u00e9\t\"quoted\""
[server]
host = "localhost"
port = 8_080
ratio = -2.50e1
limits.soft = 0xff      # dotted key
limits.hard = 1_000_000
[server.tls]
enabled = true
ciphers = [
    "aes",   # one
    "chacha",
]
[matrix]
rows = [[1, 2], [3, 4], []]
"#;

fn main() -> ExitCode {
    let doc = match Parser::new(GOOD).document() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{}", e.render("good.conf", GOOD));
            return ExitCode::FAILURE;
        }
    };
    println!("{doc}");
    for path in ["server.port", "server.limits.soft", "server.tls.ciphers.1", "matrix.rows.1.0", "matrix.rows.9", "title.x"] {
        println!("{path:>22} = {}", doc.get(path).map_or_else(|| "-".to_string(), Value::to_string));
    }
    println!("{:?}", u16::try_from(doc.get("server.port").unwrap()));
    println!("{:?}", u16::try_from(doc.get("server.limits.hard").unwrap()));
    println!("{:?}", <&str>::try_from(doc.get("server.tls.enabled").unwrap()));
    println!("{:?}", Vec::<String>::try_from(doc.get("server.tls.ciphers").unwrap()));
    println!("{:?}", bool::try_from(&Value::Float(0.5)));

    let bad = [
        "a = 1\nb = \"abc\nc = 2",
        "[server\nport = 1",
        "name = bob",
        "x = 1\ny = 2\nx = 3",
        "list = [1, 2, \"three\"]",
        "größe = 99999999999999999999",
        "a = 1\n[a]\nb = 2",
        "a = 1 2",
        "s = \"\\q\"",
        "\n\n\n\n\n\n\n\n\nversion = 1.2.3",
        "k =",
        "= 5",
        "s = \"\\ud800\"",
    ];
    let mut failures = 0u8;
    for (i, src) in bad.iter().enumerate() {
        match Parser::new(src).document() {
            Ok(v) => println!("#{i}: accepted {v}"),
            Err(e) => {
                failures += 1;
                print!("{}", e.render(&format!("bad{i}.conf"), src));
            }
        }
    }
    println!("{failures} of {} rejected", bad.len());
    eprintln!("exiting with the number of failures");
    ExitCode::from(failures)
}
