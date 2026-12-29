//! A Scheme-flavoured interpreter: closures, tail calls, macros by quasiquote, and errors with a trace.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

#[derive(Clone)]
enum Value {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    Sym(Symbol),
    Pair(Rc<(Value, Value)>),
    Builtin(&'static str, fn(&[Value]) -> Res),
    Lambda(Rc<Lambda>),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Symbol(u32);

thread_local! {
    static NAMES: RefCell<(Vec<Rc<str>>, HashMap<Rc<str>, Symbol>)> = RefCell::default();
}

impl Symbol {
    fn new(s: &str) -> Symbol {
        NAMES.with_borrow_mut(|(names, map)| {
            if let Some(&sym) = map.get(s) {
                return sym;
            }
            let sym = Symbol(names.len() as u32);
            let rc: Rc<str> = s.into();
            names.push(rc.clone());
            map.insert(rc, sym);
            sym
        })
    }
    fn name(self) -> Rc<str> {
        NAMES.with_borrow(|(names, _)| names[self.0 as usize].clone())
    }
}

struct Lambda {
    name: RefCell<Option<Symbol>>,
    params: Vec<Symbol>,
    rest: Option<Symbol>,
    body: Vec<Value>,
    env: Rc<Env>,
    is_macro: bool,
}

struct Env {
    vars: RefCell<HashMap<Symbol, Value>>,
    parent: Option<Rc<Env>>,
}

#[derive(Debug, Clone)]
struct LispError {
    message: String,
    trace: Vec<String>,
}

type Res<T = Value> = Result<T, LispError>;

fn fail<T>(message: impl Into<String>) -> Res<T> {
    Err(LispError { message: message.into(), trace: vec![] })
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Nil => write!(f, "()"),
            Value::Bool(b) => write!(f, "#{}", if *b { 't' } else { 'f' }),
            Value::Int(i) => write!(f, "{i}"),
            Value::Float(x) => write!(f, "{x:?}"),
            Value::Str(s) if f.alternate() => write!(f, "{s}"),
            Value::Str(s) => write!(f, "{s:?}"),
            Value::Sym(s) => f.write_str(&s.name()),
            Value::Builtin(n, _) => write!(f, "<builtin {n}>"),
            Value::Lambda(l) => match *l.name.borrow() {
                Some(n) => write!(f, "<lambda {}>", n.name()),
                None => write!(f, "<lambda>"),
            },
            Value::Pair(p) => {
                f.write_str("(")?;
                let mut cur = p;
                loop {
                    if f.alternate() { write!(f, "{:#}", cur.0)? } else { write!(f, "{}", cur.0)? }
                    match &cur.1 {
                        Value::Nil => break,
                        Value::Pair(next) => {
                            f.write_str(" ")?;
                            cur = next;
                        }
                        other => {
                            write!(f, " . {other}")?;
                            break;
                        }
                    }
                }
                f.write_str(")")
            }
        }
    }
}

impl Value {
    fn cons(a: Value, b: Value) -> Value {
        Value::Pair(Rc::new((a, b)))
    }
    fn list(items: impl IntoIterator<Item = Value, IntoIter: DoubleEndedIterator>) -> Value {
        items.into_iter().rev().fold(Value::Nil, |acc, v| Value::cons(v, acc))
    }
    fn to_vec(&self) -> Res<Vec<Value>> {
        let mut out = vec![];
        let mut cur = self.clone();
        loop {
            cur = match &cur {
                Value::Nil => return Ok(out),
                Value::Pair(p) => {
                    out.push(p.0.clone());
                    p.1.clone()
                }
                other => return fail(format!("improper list ending in {other}")),
            };
        }
    }
    fn truthy(&self) -> bool {
        !matches!(self, Value::Bool(false))
    }
    fn equal(&self, o: &Value) -> bool {
        match (self, o) {
            (Value::Nil, Value::Nil) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Sym(a), Value::Sym(b)) => a == b,
            (Value::Pair(a), Value::Pair(b)) => Rc::ptr_eq(a, b) || (a.0.equal(&b.0) && a.1.equal(&b.1)),
            (Value::Lambda(a), Value::Lambda(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

// deep lists must not blow the stack when they are dropped
impl Drop for Lambda {
    fn drop(&mut self) {
        LAMBDAS.with(|n| n.set(n.get() + 1));
    }
}
thread_local!(static LAMBDAS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });

struct Reader<'a> {
    src: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while let Some(&c) = self.src.get(self.pos) {
            match c {
                b';' => while self.src.get(self.pos).is_some_and(|&c| c != b'\n') { self.pos += 1 },
                c if c.is_ascii_whitespace() => self.pos += 1,
                _ => break,
            }
        }
    }

    fn read(&mut self) -> Res<Option<Value>> {
        self.skip();
        let Some(&c) = self.src.get(self.pos) else { return Ok(None) };
        self.pos += 1;
        let quote = |r: &mut Self, name: &str| -> Res<Option<Value>> {
            let v = r.read()?.ok_or(LispError { message: format!("nothing after {name}"), trace: vec![] })?;
            Ok(Some(Value::list([Value::Sym(Symbol::new(name)), v])))
        };
        match c {
            b'(' => {
                let mut items = Vec::new();
                let mut tail = Value::Nil;
                loop {
                    self.skip();
                    match self.src.get(self.pos) {
                        None => return fail("missing )"),
                        Some(b')') => {
                            self.pos += 1;
                            break;
                        }
                        Some(b'.') if self.src.get(self.pos + 1) == Some(&b' ') => {
                            self.pos += 1;
                            tail = self.read()?.unwrap_or(Value::Nil);
                        }
                        Some(_) => items.extend(self.read()?),
                    }
                }
                Ok(Some(items.into_iter().rfold(tail, |acc, v| Value::cons(v, acc))))
            }
            b')' => fail(format!("unexpected ) at {}", self.pos - 1)),
            b'\'' => quote(self, "quote"),
            b'`' => quote(self, "quasiquote"),
            b',' => quote(self, "unquote"),
            b'"' => {
                let start = self.pos;
                while self.src.get(self.pos).ok_or(LispError { message: "unterminated string".into(), trace: vec![] })? != &b'"' {
                    self.pos += 1;
                }
                self.pos += 1;
                Ok(Some(Value::Str(String::from_utf8_lossy(&self.src[start..self.pos - 1]).as_ref().into())))
            }
            _ => {
                let start = self.pos - 1;
                while self.src.get(self.pos).is_some_and(|c| !c.is_ascii_whitespace() && !b"()'\";".contains(c)) {
                    self.pos += 1;
                }
                let word = std::str::from_utf8(&self.src[start..self.pos]).unwrap();
                Ok(Some(match word {
                    "#t" => Value::Bool(true),
                    "#f" => Value::Bool(false),
                    w => w.parse().map(Value::Int).or_else(|_| if w.contains(|c: char| c.is_ascii_digit()) { w.parse().map(Value::Float) } else { "".parse::<f64>().map(Value::Float) }).unwrap_or_else(|_| Value::Sym(Symbol::new(w))),
                }))
            }
        }
    }
}

impl Env {
    fn child(parent: &Rc<Env>) -> Rc<Env> {
        Rc::new(Env { vars: RefCell::default(), parent: Some(Rc::clone(parent)) })
    }
    fn get(&self, s: Symbol) -> Option<Value> {
        let mut env = self;
        loop {
            if let Some(v) = env.vars.borrow().get(&s) {
                return Some(v.clone());
            }
            env = env.parent.as_deref()?;
        }
    }
    fn set(&self, s: Symbol, v: Value) -> bool {
        if let Some(slot) = self.vars.borrow_mut().get_mut(&s) {
            *slot = v;
            return true;
        }
        self.parent.as_ref().is_some_and(|p| p.set(s, v))
    }
}

struct Forms {
    names: HashMap<Symbol, &'static str>,
}

impl Forms {
    fn new() -> Self {
        let list = ["quote", "if", "define", "set!", "lambda", "begin", "let", "quasiquote", "defmacro", "and", "or", "cond"];
        Forms { names: list.into_iter().map(|n| (Symbol::new(n), n)).collect() }
    }

    fn lambda(&self, spec: &Value, body: &[Value], env: &Rc<Env>, is_macro: bool) -> Res<Rc<Lambda>> {
        let mut params = vec![];
        let mut cur = spec.clone();
        let rest = loop {
            cur = match &cur {
                Value::Nil => break None,
                Value::Sym(s) => break Some(*s),
                Value::Pair(p) => match &p.0 {
                    Value::Sym(s) => {
                        params.push(*s);
                        p.1.clone()
                    }
                    other => return fail(format!("bad parameter {other}")),
                },
                other => return fail(format!("bad parameter list {other}")),
            };
        };
        Ok(Rc::new(Lambda { name: RefCell::new(None), params, rest, body: body.to_vec(), env: env.clone(), is_macro }))
    }

    fn bind(&self, l: &Lambda, args: &[Value]) -> Res<Rc<Env>> {
        let name = || l.name.borrow().map_or("lambda".into(), |n| n.name());
        if args.len() < l.params.len() || (l.rest.is_none() && args.len() > l.params.len()) {
            return fail(format!("{} takes {}{} arguments, got {}", name(), if l.rest.is_some() { "at least " } else { "" }, l.params.len(), args.len()));
        }
        let env = Env::child(&l.env);
        let (fixed, more) = args.split_at(l.params.len());
        env.vars.borrow_mut().extend(l.params.iter().copied().zip(fixed.iter().cloned()));
        if let Some(r) = l.rest {
            env.vars.borrow_mut().insert(r, Value::list(more.to_vec()));
        }
        Ok(env)
    }

    fn quasi(&self, v: &Value, env: &Rc<Env>) -> Res {
        match v {
            Value::Pair(p) => {
                if let (Value::Sym(s), Value::Pair(arg)) = &**p {
                    if &*s.name() == "unquote" {
                        return self.eval(arg.0.clone(), env.clone());
                    }
                }
                Ok(Value::cons(self.quasi(&p.0, env)?, self.quasi(&p.1, env)?))
            }
            other => Ok(other.clone()),
        }
    }

    fn eval(&self, mut expr: Value, mut env: Rc<Env>) -> Res {
        // tail positions loop instead of recursing
        loop {
            let pair = match &expr {
                Value::Sym(s) => return env.get(*s).map_or_else(|| fail(format!("undefined variable {}", s.name())), Ok),
                Value::Pair(p) => p.clone(),
                _ => return Ok(expr),
            };
            let form = if let Value::Sym(s) = pair.0 { self.names.get(&s).copied() } else { None };
            let args = pair.1.to_vec()?;
            let arg = |i: usize| args.get(i).cloned().ok_or_else(|| LispError { message: format!("malformed {}", form.unwrap_or("call")), trace: vec![] });
            let mut sequence = |body: &[Value], env: &Rc<Env>| -> Res<Value> {
                let Some((last, init)) = body.split_last() else { return Ok(Value::Nil) };
                for e in init {
                    self.eval(e.clone(), env.clone())?;
                }
                Ok(last.clone())
            };
            match form {
                Some("quote") => return arg(0),
                Some("quasiquote") => return self.quasi(&arg(0)?, &env),
                Some("if") => {
                    expr = if self.eval(arg(0)?, env.clone())?.truthy() { arg(1)? } else { args.get(2).cloned().unwrap_or(Value::Nil) };
                }
                Some("define" | "defmacro") => {
                    let (name, value) = match &arg(0)? {
                        Value::Sym(s) => (*s, self.eval(arg(1)?, env.clone())?),
                        Value::Pair(p) => match &p.0 {
                            Value::Sym(s) => (*s, Value::Lambda(self.lambda(&p.1, &args[1..], &env, form == Some("defmacro"))?)),
                            other => return fail(format!("cannot define {other}")),
                        },
                        other => return fail(format!("cannot define {other}")),
                    };
                    if let Value::Lambda(l) = &value {
                        l.name.borrow_mut().get_or_insert(name);
                    }
                    env.vars.borrow_mut().insert(name, value);
                    return Ok(Value::Sym(name));
                }
                Some("set!") => {
                    let Value::Sym(s) = arg(0)? else { return fail("set! needs a name") };
                    let v = self.eval(arg(1)?, env.clone())?;
                    return if env.set(s, v) { Ok(Value::Nil) } else { fail(format!("set! of undefined {}", s.name())) };
                }
                Some("lambda") => return Ok(Value::Lambda(self.lambda(&arg(0)?, &args[1..], &env, false)?)),
                Some("begin") => expr = sequence(&args, &env)?,
                Some("let") => {
                    let inner = Env::child(&env);
                    for b in arg(0)?.to_vec()? {
                        match &b.to_vec()?[..] {
                            [Value::Sym(s), init] => {
                                let v = self.eval(init.clone(), env.clone())?;
                                inner.vars.borrow_mut().insert(*s, v);
                            }
                            _ => return fail(format!("bad binding {b}")),
                        }
                    }
                    expr = sequence(&args[1..], &inner)?;
                    env = inner;
                }
                Some(op @ ("and" | "or")) => {
                    let Some((last, init)) = args.split_last() else { return Ok(Value::Bool(op == "and")) };
                    for e in init {
                        let v = self.eval(e.clone(), env.clone())?;
                        if v.truthy() == (op == "or") {
                            return Ok(v);
                        }
                    }
                    expr = last.clone();
                }
                Some("cond") => {
                    let mut chosen = None;
                    for c in &args {
                        let clause = c.to_vec()?;
                        let test = clause.first().ok_or(LispError { message: "empty clause".into(), trace: vec![] })?;
                        if matches!(test, Value::Sym(s) if *s.name() == *"else") || self.eval(test.clone(), env.clone())?.truthy() {
                            chosen = Some(sequence(&clause[1..], &env)?);
                            break;
                        }
                    }
                    match chosen {
                        Some(e) => expr = e,
                        None => return Ok(Value::Nil),
                    }
                }
                Some(other) => unreachable!("{other}"),
                None => {
                    let f = self.eval(pair.0.clone(), env.clone())?;
                    let values = match &f {
                        Value::Lambda(l) if l.is_macro => args,
                        _ => args.iter().map(|a| self.eval(a.clone(), env.clone())).collect::<Res<_>>()?,
                    };
                    match &f {
                        Value::Builtin(name, f) => {
                            return f(&values).map_err(|mut e| {
                                e.trace.push(name.to_string());
                                e
                            });
                        }
                        Value::Lambda(l) => {
                            let inner = self.bind(l, &values)?;
                            let last = sequence(&l.body, &inner).map_err(|mut e| {
                                e.trace.extend(l.name.borrow().map(|n| n.name().to_string()));
                                e
                            })?;
                            if l.is_macro {
                                expr = self.eval(last, inner)?;
                            } else {
                                (expr, env) = (last, inner);
                            }
                        }
                        other => return fail(format!("{other} is not a function")),
                    }
                }
            }
        }
    }
}

fn arithmetic(args: &[Value], ints: fn(i64, i64) -> Option<i64>, floats: fn(f64, f64) -> f64) -> Res {
    let [first, rest @ ..] = args else { return fail("no arguments") };
    rest.iter().try_fold(first.clone(), |a, b| match (&a, b) {
        (Value::Int(x), Value::Int(y)) => ints(*x, *y).map(Value::Int).map_or_else(|| fail(format!("cannot compute with {x} and {y}")), Ok),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(floats(*x, *y))),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(floats(*x as f64, *y))),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(floats(*x, *y as f64))),
        (Value::Int(_) | Value::Float(_), other) | (other, _) => fail(format!("{other} is not a number")),
    })
}

fn global() -> Rc<Env> {
    let builtins: &[(&'static str, fn(&[Value]) -> Res)] = &[
        ("+", |a| arithmetic(a, i64::checked_add, |x, y| x + y)),
        ("-", |a| arithmetic(a, i64::checked_sub, |x, y| x - y)),
        ("*", |a| arithmetic(a, i64::checked_mul, |x, y| x * y)),
        ("/", |a| arithmetic(a, i64::checked_div, |x, y| x / y)),
        ("mod", |a| arithmetic(a, i64::checked_rem_euclid, f64::rem_euclid)),
        ("<", |a| match a {
            [Value::Int(x), Value::Int(y)] => Ok(Value::Bool(x < y)),
            [Value::Float(x), Value::Float(y)] => Ok(Value::Bool(x < y)),
            _ => fail("< needs two numbers of a kind"),
        }),
        ("=", |a| Ok(Value::Bool(a.windows(2).all(|w| w[0].equal(&w[1]))))),
        ("cons", |a| if let [x, y] = a { Ok(Value::cons(x.clone(), y.clone())) } else { fail("cons needs two arguments") }),
        ("car", |a| match a { [Value::Pair(p)] => Ok(p.0.clone()), _ => fail(format!("car of {}", Value::list(a.to_vec()))) }),
        ("cdr", |a| match a { [Value::Pair(p)] => Ok(p.1.clone()), _ => fail(format!("cdr of {}", Value::list(a.to_vec()))) }),
        ("null?", |a| Ok(Value::Bool(matches!(a, [Value::Nil])))),
        ("list", |a| Ok(Value::list(a.to_vec()))),
        ("display", |a| {
            println!("  {}", a.iter().map(|v| format!("{v:#}")).collect::<Vec<_>>().join(" "));
            Ok(Value::Nil)
        }),
    ];
    let env = Env { vars: RefCell::default(), parent: None };
    for &(n, f) in builtins {
        env.vars.borrow_mut().insert(Symbol::new(n), Value::Builtin(n, f));
    }
    Rc::new(env)
}

fn run(forms: &Forms, env: &Rc<Env>, src: &str) {
    let mut r = Reader { src: src.as_bytes(), pos: 0 };
    loop {
        match r.read().and_then(|v| v.map(|v| forms.eval(v, env.clone())).transpose()) {
            Ok(None) => return,
            Ok(Some(Value::Nil)) => {}
            Ok(Some(v)) => println!("{v}"),
            Err(e) => {
                println!("error: {}{}", e.message, e.trace.iter().map(|t| format!(" <- {t}")).collect::<String>());
                if e.message.contains(')') || e.message.contains("untermin") {
                    return;
                }
            }
        }
    }
}

fn main() {
    let forms = Forms::new();
    let env = global();
    let programs = [
        "(+ 1 2 3) (* 1.5 2) (/ 7 2) (- 5) (mod -7 3) \"a\\b\" '(1 (2 . 3) x \"s\") (cons 1 2)",
        "(define (fact n) (if (= n 0) 1 (* n (fact (- n 1))))) (fact 20) (fact 21)",
        "(define (loop i acc) (cond ((= i 0) acc) (else (loop (- i 1) (+ acc i))))) (loop 20000 0)",
        "(define (map f xs) (if (null? xs) '() (cons (f (car xs)) (map f (cdr xs)))))
         (define (counter) (let ((n 0)) (lambda () (set! n (+ n 1)) n)))
         (define c (counter)) (c) (c) (map (lambda (x) (* x (c))) '(10 20 30)) c map car",
        "(defmacro (swap! a b) `(let ((tmp ,a)) (set! ,a ,b) (set! ,b tmp)))
         (define x 1) (define y 2) (swap! x y) (list x y) `(1 ,(+ 1 1) (x ,x))",
        "(define (sum . xs) (if (null? xs) 0 (+ (car xs) (loop2 (cdr xs))))) (define (loop2 xs) (if (null? xs) 0 (+ (car xs) (loop2 (cdr xs))))) (sum 1 2 3) (sum)",
        "(display \"hi\" 'there (list 1 \"two\" 3.0)) (and 1 #f 2) (or #f 3) (and) (or) (begin 1 2 3)",
        "nope (car 5) (map 1 2 3) (1 2) (fact \"x\") (set! zz 1) (/ 1 0) (let ((a)) a) (lambda (1) 1) (if)",
        "(define (even? n) (if (= n 0) #t (odd? (- n 1)))) (define (odd? n) (if (= n 0) #f (even? (- n 1)))) (even? 10001)",
        "(1 2",
        "(display 1) )",
        "\"abc",
        "; only a comment",
    ];
    for p in programs {
        println!("> {}", p.lines().next().unwrap_or(""));
        run(&forms, &env, p);
    }
    println!("{} symbols, {} lambdas gone", NAMES.with(|n| n.borrow().0.len()), LAMBDAS.with(|n| n.get()));
    println!("{}", Rc::strong_count(&env) > 1);
}
