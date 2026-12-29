//! Logic templates: {{ path | filter }}, {% if %}, {% for %}, {% include %}; compiled to closures.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
enum Val {
    Nil,
    Bool(bool),
    Num(f64),
    Str(Rc<str>),
    List(Rc<[Val]>),
    Map(Rc<BTreeMap<String, Val>>),
}

macro_rules! val {
    (nil) => { Val::Nil };
    ([ $($x:tt),* $(,)? ]) => { Val::List(Rc::from(vec![$(val!($x)),*])) };
    ({ $($k:ident : $v:tt),* $(,)? }) => {{
        #[allow(unused_mut)]
        let mut m = BTreeMap::new();
        $( m.insert(stringify!($k).to_string(), val!($v)); )*
        Val::Map(Rc::new(m))
    }};
    ($e:expr) => { Val::from($e) };
}

impl From<bool> for Val { fn from(b: bool) -> Val { Val::Bool(b) } }
impl From<i32> for Val { fn from(n: i32) -> Val { Val::Num(n.into()) } }
impl From<f64> for Val { fn from(n: f64) -> Val { Val::Num(n) } }
impl From<&str> for Val { fn from(s: &str) -> Val { Val::Str(s.into()) } }
impl From<String> for Val { fn from(s: String) -> Val { Val::Str(Rc::from(s)) } }

impl fmt::Display for Val {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Val::Nil => Ok(()),
            Val::Bool(b) => write!(f, "{b}"),
            Val::Num(n) => write!(f, "{n}"),
            Val::Str(s) => f.write_str(s),
            Val::List(l) => {
                for (i, v) in l.iter().enumerate() {
                    write!(f, "{}{v}", if i == 0 { "" } else { "," })?;
                }
                Ok(())
            }
            Val::Map(m) => write!(f, "<{} keys>", m.len()),
        }
    }
}

impl Val {
    fn truthy(&self) -> bool {
        match self {
            Val::Nil => false,
            Val::Bool(b) => *b,
            Val::Num(n) => *n != 0.0,
            Val::Str(s) => !s.is_empty(),
            Val::List(l) => !l.is_empty(),
            Val::Map(m) => !m.is_empty(),
        }
    }
}

#[derive(Debug, PartialEq)]
struct TemplateError {
    line: usize,
    kind: ErrorKind,
}

#[derive(Debug, PartialEq)]
enum ErrorKind {
    Unclosed(&'static str),
    UnknownTag(String),
    UnknownFilter { name: String, suggestion: Option<&'static str> },
    Unexpected { found: String, open: Option<String> },
    Syntax(Cow<'static, str>),
    NoTemplate(String),
    TooDeep,
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: ", self.line)?;
        match &self.kind {
            ErrorKind::Unclosed(what) => write!(f, "{what} is never closed"),
            ErrorKind::UnknownTag(t) => write!(f, "unknown tag '{t}'"),
            ErrorKind::UnknownFilter { name, suggestion: None } => write!(f, "unknown filter '{name}'"),
            ErrorKind::UnknownFilter { name, suggestion: Some(s) } => {
                write!(f, "unknown filter '{name}', did you mean '{s}'?")
            }
            ErrorKind::Unexpected { found, open } => {
                write!(f, "unexpected '{found}'")?;
                open.iter().try_for_each(|o| write!(f, " inside '{o}'"))
            }
            ErrorKind::Syntax(s) => f.write_str(s),
            ErrorKind::NoTemplate(n) => write!(f, "no template named {n:?}"),
            ErrorKind::TooDeep => f.write_str("includes nested too deeply"),
        }
    }
}

type Scope<'s> = Vec<(Cow<'s, str>, Val)>;
type Render = Box<dyn Fn(&Env, &mut Scope<'_>, &mut String, usize) -> Result<(), TemplateError>>;
type Getter = Rc<dyn Fn(&Scope<'_>) -> Val>;
type Filter = fn(Val, &[Val]) -> Val;

#[derive(Default)]
struct Env {
    templates: HashMap<&'static str, Vec<Render>>,
}

const FILTERS: &[(&str, Filter)] = &[
    ("upper", |v, _| v.to_string().to_uppercase().into()),
    ("length", |v, _| {
        Val::Num(match &v {
            Val::List(l) => l.len(),
            Val::Map(m) => m.len(),
            other => other.to_string().chars().count(),
        } as f64)
    }),
    ("default", |v, args| if v.truthy() { v } else { args.first().cloned().unwrap_or(Val::Nil) }),
    ("join", |v, args| match &v {
        Val::List(l) => {
            let sep = args.first().map(|a| a.to_string()).unwrap_or_default();
            l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(&sep).into()
        }
        _ => v,
    }),
    ("fixed", |v, args| match (v, args) {
        (Val::Num(n), [Val::Num(p), ..]) => format!("{n:.*}", *p as usize).into(),
        (v, _) => v,
    }),
    ("title", |v, _| {
        let s = v.to_string();
        let words = s.split(' ').map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        });
        words.collect::<Vec<_>>().join(" ").into()
    }),
    ("reverse", |v, _| match v {
        Val::List(l) => Val::List(l.iter().rev().cloned().collect()),
        other => other.to_string().chars().rev().collect::<String>().into(),
    }),
];

fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut diag = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.bytes().enumerate() {
            let next = (diag + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            diag = std::mem::replace(&mut row[j + 1], next);
        }
    }
    row[b.len()]
}

fn compile_path(src: &str) -> Result<Getter, ErrorKind> {
    let src = src.trim();
    if let Some(s) = src.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        let v = Val::from(s);
        return Ok(Rc::new(move |_| v.clone()));
    }
    if let Ok(n) = src.parse::<f64>() {
        return Ok(Rc::new(move |_| Val::Num(n)));
    }
    if src.is_empty() || src.contains(char::is_whitespace) {
        return Err(ErrorKind::Syntax(format!("bad expression {src:?}").into()));
    }
    let mut keys: Vec<String> = src.split('.').map(String::from).collect();
    let head = keys.remove(0);
    Ok(Rc::new(move |scope: &Scope| {
        let mut cur = match scope.iter().rev().find(|(k, _)| *k == head) {
            Some((_, v)) => v,
            None => return Val::Nil,
        };
        for k in &keys {
            let next = match cur {
                Val::Map(m) => m.get(k),
                Val::List(l) => k.parse::<usize>().ok().and_then(|i| l.get(i)),
                _ => None,
            };
            match next {
                Some(v) => cur = v,
                None => return Val::Nil,
            }
        }
        cur.clone()
    }))
}

fn compile_expr(src: &str) -> Result<Getter, ErrorKind> {
    let mut stages = src.split('|');
    let mut acc = compile_path(stages.next().unwrap_or(""))?;
    for stage in stages {
        let (name, args) = match stage.trim().split_once(':') {
            Some((n, a)) => (n.trim(), a.split(',').map(compile_path).collect::<Result<Vec<_>, _>>()?),
            None => (stage.trim(), Vec::new()),
        };
        let filter = FILTERS.iter().find(|(n, _)| *n == name).map(|(_, f)| *f).ok_or_else(|| {
            let best = FILTERS.iter().map(|(n, _)| (distance(name, n), *n)).min();
            ErrorKind::UnknownFilter { name: name.into(), suggestion: best.filter(|b| b.0 <= 2).map(|b| b.1) }
        })?;
        let prev = acc;
        acc = Rc::new(move |s| filter(prev(s), &args.iter().map(|a| a(s)).collect::<Vec<_>>()));
    }
    Ok(acc)
}

fn compile_condition(src: &str) -> Result<Box<dyn Fn(&Scope) -> bool>, ErrorKind> {
    if let Some(rest) = src.trim().strip_prefix("not ") {
        let inner = compile_condition(rest)?;
        return Ok(Box::new(move |s| !inner(s)));
    }
    for (op, test) in [("==", (|a, b| a == b) as fn(&Val, &Val) -> bool), ("!=", |a, b| a != b), (">", |a, b| matches!((a, b), (Val::Num(x), Val::Num(y)) if x > y))] {
        if let Some((l, r)) = src.split_once(op) {
            let (l, r) = (compile_expr(l)?, compile_expr(r)?);
            return Ok(Box::new(move |s| test(&l(s), &r(s))));
        }
    }
    let e = compile_expr(src)?;
    Ok(Box::new(move |s| e(s).truthy()))
}

struct Compiler<'t> {
    rest: &'t str,
    line: usize,
}

impl<'t> Compiler<'t> {
    fn err<T>(&self, kind: ErrorKind) -> Result<T, TemplateError> {
        Err(TemplateError { line: self.line, kind })
    }

    fn advance(&mut self, n: usize) -> &'t str {
        let (a, b) = self.rest.split_at(n);
        self.line += a.bytes().filter(|&b| b == b'\n').count();
        self.rest = b;
        a
    }

    /// Compiles until one of the `until` tags; returns the tag that ended the body.
    fn body(&mut self, until: &[&str], opener: Option<&str>) -> Result<(Vec<Render>, &'t str), TemplateError> {
        let mut out: Vec<Render> = vec![];
        let opened_at = self.line;
        loop {
            let next = ["{{", "{%"].iter().filter_map(|d| self.rest.find(d)).min().unwrap_or(self.rest.len());
            if next > 0 {
                let text = self.advance(next).to_string();
                out.push(Box::new(move |_, _, o, _| {
                    o.push_str(&text);
                    Ok(())
                }));
            }
            if self.rest.is_empty() {
                return match opener {
                    None => Ok((out, "")),
                    Some(_) => Err(TemplateError { line: opened_at, kind: ErrorKind::Unclosed("block") }),
                };
            }
            let is_expr = self.rest.starts_with("{{");
            let close = if is_expr { "}}" } else { "%}" };
            let Some(end) = self.rest.find(close) else {
                return self.err(ErrorKind::Unclosed(if is_expr { "expression" } else { "tag" }));
            };
            let line = self.line;
            let wrap = |kind| TemplateError { line, kind };
            let inner = self.advance(end + 2)[2..end].trim();
            if is_expr {
                let e = compile_expr(inner).map_err(wrap)?;
                out.push(Box::new(move |_, s, o, _| {
                    *o += &e(s).to_string();
                    Ok(())
                }));
                continue;
            }
            let (tag, arg) = inner.split_once(' ').unwrap_or((inner, ""));
            match tag {
                t if until.contains(&t) => return Ok((out, inner)),
                "if" => {
                    let mut arms = vec![(compile_condition(arg).map_err(wrap)?, vec![])];
                    let mut fallback = Vec::new();
                    loop {
                        let (body, end) = self.body(&["elif", "else", "endif"], Some("if"))?;
                        arms.last_mut().unwrap().1 = body;
                        if let Some(cond) = end.strip_prefix("elif") {
                            arms.push((compile_condition(cond).map_err(wrap)?, vec![]));
                            continue;
                        }
                        if end == "else" {
                            fallback = self.body(&["endif"], Some("else"))?.0;
                        }
                        break;
                    }
                    out.push(Box::new(move |env, s, o, d| {
                        let body = arms.iter().find(|(c, _)| c(s)).map_or(&fallback, |(_, b)| b);
                        body.iter().try_for_each(|r| r(env, s, o, d))
                    }));
                }
                "for" => {
                    let (name, list) = arg
                        .split_once(" in ")
                        .ok_or_else(|| wrap(ErrorKind::Syntax("expected 'for NAME in EXPR'".into())))?;
                    let (name, list) = (name.trim().to_string(), compile_expr(list).map_err(wrap)?);
                    let (body, end) = self.body(&["empty", "endfor"], Some("for"))?;
                    let empty = if end == "empty" { self.body(&["endfor"], Some("for"))?.0 } else { vec![] };
                    out.push(Box::new(move |env, s, o, d| {
                        let items: Vec<Val> = match list(s) {
                            Val::List(l) => l.to_vec(),
                            Val::Map(m) => m.iter().map(|(k, v)| val!([(k.as_str()), (v.clone())])).collect(),
                            _ => vec![],
                        };
                        if items.is_empty() {
                            return empty.iter().try_for_each(|r| r(env, s, o, d));
                        }
                        let mark = s.len();
                        let n = items.len();
                        for (i, item) in items.into_iter().enumerate() {
                            s.push((Cow::Owned(name.clone()), item));
                            s.push(("loop".into(), val!({ index: (i as i32 + 1), first: (i == 0), last: (i + 1 == n) })));
                            let r = body.iter().try_for_each(|r| r(env, s, o, d));
                            s.truncate(mark);
                            r?;
                        }
                        Ok(())
                    }));
                }
                "include" => {
                    let name = compile_expr(arg).map_err(wrap)?;
                    out.push(Box::new(move |env, s, o, d| {
                        let name = name(s).to_string();
                        let fail = |kind| Err(TemplateError { line, kind });
                        if d > 8 {
                            return fail(ErrorKind::TooDeep);
                        }
                        match env.templates.get(name.as_str()) {
                            Some(t) => t.iter().try_for_each(|r| r(env, s, o, d + 1)),
                            None => fail(ErrorKind::NoTemplate(name)),
                        }
                    }));
                }
                "endif" | "endfor" | "else" | "elif" | "empty" => {
                    return Err(wrap(ErrorKind::Unexpected { found: tag.to_string(), open: opener.map(Into::into) }));
                }
                _ => return Err(wrap(ErrorKind::UnknownTag(tag.to_string()))),
            }
        }
    }
}

impl From<Val> for Vec<Val> {
    fn from(v: Val) -> Self {
        vec![v]
    }
}

impl Env {
    fn add(&mut self, name: &'static str, src: &str) -> Result<(), TemplateError> {
        let (t, _) = Compiler { rest: src, line: 1 }.body(&[], None)?;
        self.templates.insert(name, t);
        Ok(())
    }
    fn render(&self, name: &str, data: &Val) -> Result<String, TemplateError> {
        let mut scope: Scope = match data {
            Val::Map(m) => m.iter().map(|(k, v)| (Cow::Borrowed(k.as_str()), v.clone())).collect(),
            other => vec![("it".into(), other.clone())],
        };
        let mut out = String::new();
        let t = self.templates.get(name).ok_or(TemplateError { line: 0, kind: ErrorKind::NoTemplate(name.into()) })?;
        t.iter().try_for_each(|r| r(self, &mut scope, &mut out, 0))?;
        Ok(out)
    }
}

fn main() {
    let data = val!({
        user: { name: "ada lovelace", admin: true, tags: ["math", "engines"] },
        items: [
            { name: "bolt", price: 0.125, qty: 40 },
            { name: "wheel", price: 19.99, qty: 0 },
            { name: "crate", price: 1250.0, qty: 1 }
        ],
        stock: { north: 3, south: 0 },
        nothing: [],
        note: nil,
        tree: { v: 1, kids: [{ v: 2, kids: [] }, { v: 3, kids: [{ v: 4, kids: [] }] }] }
    });
    let mut env = Env::default();
    env.add("page", "\
Dear {{ user.name | title }}{% if user.admin %} (admin){% endif %},
tags: {{ user.tags | reverse | join:' & ' }} ({{ user.tags|length }})
{% for i in items %}{{ loop.index }}. {{ i.name | upper }} at {{ i.price | fixed: 2 }}{% if i.qty > 10 %} plenty{% elif i.qty == 0 %} SOLD OUT{% else %} {{ i.qty }} left{% endif %}{% if not loop.last %};{% endif %}
{% endfor %}{% for x in nothing %}never{% empty %}nothing here{% endfor %}
{% for kv in stock %}[{{ kv.0 }}={{ kv.1 }}]{% endfor %} {{ note | default:'no note' }} {{ user.nope.deeper }}|{{ user }}|{{ user.tags.1 }}
{% for t in user.tags %}{% for l in user.tags %}{{ loop.index }}{% endfor %}{{ loop.first }} {% endfor %}
{% include 'node' %}").unwrap();
    env.add("node", "({{ tree.v }}{% for tree in tree.kids %}{% include 'node' %}{% endfor %})").unwrap();
    env.add("loop", "x{% include it %}").unwrap();
    println!("{}", env.render("page", &data).unwrap());
    println!("{:?}", env.render("nope", &data));
    println!("{}", env.render("loop", &val!("loop")).unwrap_err());
    println!("{}", env.render("loop", &val!("gone")).unwrap_err());

    for (i, bad) in [
        "a {{ b",
        "\n\n{% if x %}\nfoo",
        "{% if x %}{% endfor %}",
        "{% endif %}",
        "{{ x | uper }}",
        "{{ x | frobnicate }}",
        "line\n{% while x %}",
        "{% for x of y %}{% endfor %}",
        "{{ a b }}",
        "{% if x %}\n{% else %}\n{% for a in b %}{% endif %}",
        "{% if }}",
        "{{ }}",
    ]
    .iter()
    .enumerate()
    {
        match env.add("bad", bad) {
            Ok(()) => println!("{i}: compiled"),
            Err(e) => println!("{i}: {e}"),
        }
    }
}
