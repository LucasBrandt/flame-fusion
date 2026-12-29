//! Hindley-Milner type inference for a small ML, with unification over shared cells.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

type TypeRef = Rc<Type>;

#[derive(Debug)]
enum Type {
    Var(RefCell<VarState>),
    Con(&'static str, Vec<TypeRef>),
    Fun(TypeRef, TypeRef),
    Generic(usize),
}

#[derive(Debug, Clone)]
enum VarState {
    Unbound { id: usize, level: usize },
    Link(TypeRef),
}

#[derive(Debug, Clone)]
enum Expr {
    Int(i64),
    Bool(bool),
    Var(String),
    Lam(String, Box<Expr>),
    App(Box<Expr>, Box<Expr>),
    Let { name: String, rec: bool, value: Box<Expr>, body: Box<Expr> },
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Pair(Box<Expr>, Box<Expr>),
    Nil,
}

#[derive(Debug)]
enum TypeError {
    Mismatch(String, String),
    Infinite(String, String),
    Unknown(String),
    Parse(String),
}

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeError::Mismatch(a, b) => write!(f, "cannot unify {a} with {b}"),
            TypeError::Infinite(v, t) => write!(f, "infinite type: {v} = {t}"),
            TypeError::Unknown(n) => write!(f, "unbound variable {n}"),
            TypeError::Parse(m) => write!(f, "parse error: {m}"),
        }
    }
}

struct Lexer<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Lexer<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        self.rest = self.rest.trim_start();
        let first = self.rest.chars().next()?;
        let len = if first.is_alphanumeric() || first == '_' {
            self.rest.find(|c: char| !c.is_alphanumeric() && c != '_' && c != '\'').unwrap_or(self.rest.len())
        } else if ["->", "::", "<=", "=="].iter().any(|op| self.rest.starts_with(op)) {
            2
        } else {
            first.len_utf8()
        };
        let (tok, rest) = self.rest.split_at(len);
        self.rest = rest;
        Some(tok)
    }
}

struct Parser<'a> {
    toks: std::iter::Peekable<Lexer<'a>>,
}

const KEYWORDS: [&str; 8] = ["let", "rec", "in", "if", "then", "else", "fun", "end"];

impl<'a> Parser<'a> {
    fn parse(src: &'a str) -> Result<Expr, TypeError> {
        let mut p = Parser { toks: Lexer { rest: src }.peekable() };
        let e = p.expr()?;
        match p.toks.next() {
            None => Ok(e),
            Some(t) => Err(TypeError::Parse(format!("unexpected `{t}`"))),
        }
    }

    fn want(&mut self, t: &str) -> Result<(), TypeError> {
        match self.toks.next() {
            Some(x) if x == t => Ok(()),
            x => Err(TypeError::Parse(format!("expected `{t}`, got `{}`", x.unwrap_or("<end>")))),
        }
    }

    fn name(&mut self) -> Result<String, TypeError> {
        match self.toks.next() {
            Some(x) if x.starts_with(char::is_alphabetic) && !KEYWORDS.contains(&x) => Ok(x.into()),
            x => Err(TypeError::Parse(format!("expected a name, got {x:?}"))),
        }
    }

    fn expr(&mut self) -> Result<Expr, TypeError> {
        if self.toks.next_if_eq(&"let").is_some() {
            let rec = self.toks.next_if_eq(&"rec").is_some();
            let name = self.name()?;
            let mut params = vec![];
            while self.toks.peek() != Some(&"=") {
                params.push(self.name()?);
            }
            self.want("=")?;
            let value = self.expr()?;
            self.want("in")?;
            let body = Box::new(self.expr()?);
            let value = params.into_iter().rev().fold(value, |e, p| Expr::Lam(p, Box::new(e)));
            return Ok(Expr::Let { name, rec, value: Box::new(value), body });
        }
        if self.toks.next_if_eq(&"if").is_some() {
            let c = self.expr()?;
            self.want("then")?;
            let t = self.expr()?;
            self.want("else")?;
            return Ok(Expr::If(c.into(), t.into(), self.expr()?.into()));
        }
        if self.toks.next_if_eq(&"fun").is_some() {
            let p = self.name()?;
            self.want("->")?;
            return Ok(Expr::Lam(p, Box::new(self.expr()?)));
        }
        self.binary(0)
    }

    fn binary(&mut self, min: u8) -> Result<Expr, TypeError> {
        let mut lhs = self.application()?;
        while let Some(&op) = self.toks.peek() {
            let (prec, right) = match op {
                "<=" | "==" => (1, false),
                "::" => (2, true),
                "+" | "-" => (3, false),
                "*" => (4, false),
                _ => break,
            };
            if prec < min {
                break;
            }
            self.toks.next();
            let rhs = self.binary(if right { prec } else { prec + 1 })?;
            let f = Expr::App(Box::new(Expr::Var(op.to_string())), Box::new(lhs));
            lhs = Expr::App(Box::new(f), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn application(&mut self) -> Result<Expr, TypeError> {
        let mut e = self.atom()?;
        while self.toks.peek().is_some_and(|t| {
            *t == "(" || *t == "[" || (t.starts_with(char::is_alphanumeric) && !KEYWORDS.contains(t))
        }) {
            e = Expr::App(Box::new(e), Box::new(self.atom()?));
        }
        Ok(e)
    }

    fn atom(&mut self) -> Result<Expr, TypeError> {
        let t = self.toks.next().ok_or_else(|| TypeError::Parse("unexpected end".into()))?;
        Ok(match t {
            "(" => {
                let e = self.expr()?;
                if self.toks.next_if_eq(&",").is_some() {
                    let b = self.expr()?;
                    self.want(")")?;
                    Expr::Pair(Box::new(e), Box::new(b))
                } else {
                    self.want(")")?;
                    e
                }
            }
            "[" => {
                self.want("]")?;
                Expr::Nil
            }
            "true" | "false" => Expr::Bool(t == "true"),
            _ if t.as_bytes()[0].is_ascii_digit() => {
                Expr::Int(t.parse().map_err(|e| TypeError::Parse(format!("{t}: {e}")))?)
            }
            _ if t.starts_with(char::is_alphabetic) && !KEYWORDS.contains(&t) => Expr::Var(t.to_owned()),
            _ => return Err(TypeError::Parse(format!("unexpected `{t}`"))),
        })
    }
}

#[derive(Default)]
struct Infer {
    next: Cell<usize>,
    level: Cell<usize>,
}

fn con(name: &'static str) -> TypeRef {
    Rc::new(Type::Con(name, Vec::new()))
}
fn fun(a: TypeRef, b: TypeRef) -> TypeRef {
    Rc::new(Type::Fun(a, b))
}

fn resolve(t: &TypeRef) -> TypeRef {
    if let Type::Var(cell) = &**t {
        let target = match &*cell.borrow() {
            VarState::Link(next) => resolve(next),
            VarState::Unbound { .. } => return Rc::clone(t),
        };
        // path compression
        *cell.borrow_mut() = VarState::Link(target.clone());
        return target;
    }
    t.clone()
}

impl Infer {
    fn fresh(&self) -> TypeRef {
        let id = self.next.replace(self.next.get() + 1);
        Rc::new(Type::Var(RefCell::new(VarState::Unbound { id, level: self.level.get() })))
    }

    fn occurs(&self, id: usize, level: usize, t: &TypeRef) -> bool {
        let t = resolve(t);
        match &*t {
            Type::Var(cell) => {
                let mut state = cell.borrow_mut();
                match &mut *state {
                    VarState::Unbound { id: other, level: l } => {
                        *l = level.min(*l);
                        *other == id
                    }
                    VarState::Link(_) => unreachable!("resolved"),
                }
            }
            Type::Con(_, args) => args.iter().any(|a| self.occurs(id, level, a)),
            Type::Fun(a, b) => self.occurs(id, level, a) || self.occurs(id, level, b),
            Type::Generic(_) => false,
        }
    }

    fn unify(&self, a: &TypeRef, b: &TypeRef) -> Result<(), TypeError> {
        let (a, b) = (resolve(a), resolve(b));
        if Rc::ptr_eq(&a, &b) {
            return Ok(());
        }
        match (&*a, &*b) {
            (Type::Var(cell), _) => {
                let VarState::Unbound { id, level } = cell.borrow().clone() else { unreachable!() };
                if self.occurs(id, level, &b) {
                    let mut names = Names::default();
                    return Err(TypeError::Infinite(names.show(&a), names.show(&b)));
                }
                *cell.borrow_mut() = VarState::Link(b.clone());
                Ok(())
            }
            (_, Type::Var(_)) => self.unify(&b, &a),
            (Type::Con(x, xs), Type::Con(y, ys)) if x == y && xs.len() == ys.len() => {
                xs.iter().zip(ys).try_for_each(|(x, y)| self.unify(x, y))
            }
            (Type::Fun(a1, r1), Type::Fun(a2, r2)) => {
                self.unify(a1, a2)?;
                self.unify(r1, r2)
            }
            _ => {
                let mut names = Names::default();
                Err(TypeError::Mismatch(names.show(&a), names.show(&b)))
            }
        }
    }

    fn generalize(&self, t: &TypeRef) -> TypeRef {
        let t = resolve(t);
        match &*t {
            Type::Var(cell) => match *cell.borrow() {
                VarState::Unbound { id, level } if level > self.level.get() => Rc::new(Type::Generic(id)),
                _ => t.clone(),
            },
            Type::Con(n, args) => Rc::new(Type::Con(n, args.iter().map(|a| self.generalize(a)).collect())),
            Type::Fun(a, b) => fun(self.generalize(a), self.generalize(b)),
            Type::Generic(_) => t,
        }
    }

    fn instantiate(&self, t: &TypeRef, map: &mut BTreeMap<usize, TypeRef>) -> TypeRef {
        match &**t {
            Type::Generic(id) => map.entry(*id).or_insert_with(|| self.fresh()).clone(),
            Type::Con(n, args) => Rc::new(Type::Con(n, args.iter().map(|a| self.instantiate(a, map)).collect())),
            Type::Fun(a, b) => fun(self.instantiate(a, map), self.instantiate(b, map)),
            Type::Var(_) => t.clone(),
        }
    }

    fn infer(&self, env: &Env<'_>, e: &Expr) -> Result<TypeRef, TypeError> {
        Ok(match e {
            Expr::Int(_) => con("int"),
            Expr::Bool(_) => con("bool"),
            Expr::Nil => Rc::new(Type::Con("list", vec![self.fresh()])),
            Expr::Var(n) => {
                let t = env.lookup(n).ok_or_else(|| TypeError::Unknown(n.clone()))?;
                self.instantiate(&t, &mut BTreeMap::new())
            }
            Expr::Lam(p, body) => {
                let a = self.fresh();
                let r = self.infer(&env.bind(p, a.clone()), body)?;
                fun(a, r)
            }
            Expr::App(f, x) => {
                let (tf, tx) = (self.infer(env, f)?, self.infer(env, x)?);
                let r = self.fresh();
                self.unify(&tf, &fun(tx, r.clone()))?;
                r
            }
            Expr::Let { name, rec, value, body } => {
                self.level.set(self.level.get() + 1);
                let tv = if *rec {
                    let me = self.fresh();
                    self.infer(&env.bind(name, me.clone()), value).and_then(|t| self.unify(&me, &t).map(|_| t))
                } else {
                    self.infer(env, value)
                };
                self.level.set(self.level.get() - 1);
                let tv = self.generalize(&tv?);
                self.infer(&env.bind(name, tv), body)?
            }
            Expr::If(c, a, b) => {
                self.unify(&self.infer(env, c)?, &con("bool"))?;
                let t = self.infer(env, a)?;
                self.unify(&t, &self.infer(env, b)?)?;
                t
            }
            Expr::Pair(a, b) => Rc::new(Type::Con("*", vec![self.infer(env, a)?, self.infer(env, b)?])),
        })
    }
}

/// Environment as a linked list living on the stack.
struct Env<'p> {
    entry: Option<(&'p str, TypeRef)>,
    parent: Option<&'p Env<'p>>,
}

impl<'p> Env<'p> {
    fn bind(&'p self, name: &'p str, t: TypeRef) -> Env<'p> {
        Env { entry: Some((name, t)), parent: Some(self) }
    }
    fn lookup(&self, name: &str) -> Option<TypeRef> {
        std::iter::successors(Some(self), |e| e.parent)
            .filter_map(|e| e.entry.as_ref())
            .find(|(n, _)| *n == name)
            .map(|(_, t)| t.clone())
    }
}

#[derive(Default)]
struct Names(Vec<usize>);

impl Names {
    fn show(&mut self, t: &TypeRef) -> String {
        self.at(t, 0)
    }
    fn at(&mut self, t: &TypeRef, prec: u8) -> String {
        let t = resolve(t);
        let wrap = |s: String, yes: bool| if yes { format!("({s})") } else { s };
        match &*t {
            Type::Generic(id) => self.name(*id),
            Type::Var(c) => match &*c.borrow() {
                VarState::Unbound { id, .. } => self.name(*id),
                VarState::Link(_) => unreachable!(),
            },
            Type::Fun(a, b) => {
                let (a, b) = (self.at(a, 1), self.at(b, 0));
                wrap(format!("{a} -> {b}"), prec > 0)
            }
            Type::Con("*", args) => {
                let parts: Vec<_> = args.iter().map(|a| self.at(a, 2)).collect();
                wrap(parts.join(" * "), prec > 1)
            }
            Type::Con(n, args) => args.iter().map(|a| self.at(a, 2) + " ").collect::<String>() + n,
        }
    }
    fn name(&mut self, id: usize) -> String {
        let i = self.0.iter().position(|&x| x == id).unwrap_or_else(|| {
            self.0.push(id);
            self.0.len() - 1
        });
        let mut s = format!("'{}", char::from(b'a' + (i % 26) as u8));
        if i >= 26 {
            s += &(i / 26).to_string();
        }
        s
    }
}

fn check(src: &str) -> Result<String, TypeError> {
    let e = Parser::parse(src)?;
    let inf = Infer::default();
    let (int, boolean) = (con("int"), con("bool"));
    let g = |i| Rc::new(Type::Generic(i));
    let list = |t: TypeRef| Rc::new(Type::Con("list", vec![t]));
    let root = Env { entry: None, parent: None };
    let mut chain: Vec<(&str, TypeRef)> = vec![
        ("fst", fun(Rc::new(Type::Con("*", vec![g(0), g(1)])), g(0))),
        ("snd", fun(Rc::new(Type::Con("*", vec![g(0), g(1)])), g(1))),
        ("::", fun(g(0), fun(list(g(0)), list(g(0))))),
        ("head", fun(list(g(0)), g(0))),
        ("tail", fun(list(g(0)), list(g(0)))),
        ("null", fun(list(g(0)), boolean.clone())),
        ("==", fun(g(0), fun(g(0), boolean.clone()))),
        ("<=", fun(int.clone(), fun(int.clone(), boolean))),
    ];
    for op in ["+", "-", "*"] {
        chain.push((op, fun(int.clone(), fun(int.clone(), int.clone()))));
    }
    fn with(inf: &Infer, env: &Env, rest: &[(&str, TypeRef)], e: &Expr) -> Result<TypeRef, TypeError> {
        match rest {
            [] => inf.infer(env, e),
            [(n, t), more @ ..] => with(inf, &env.bind(n, t.clone()), more, e),
        }
    }
    let t = with(&inf, &root, &chain, &e)?;
    Ok(Names::default().show(&t))
}

fn main() {
    let programs = [
        "1 + 2 * 3",
        "fun x -> x",
        "fun f -> fun g -> fun x -> f (g x)",
        "let id x = x in (id 1, id true)",
        "let twice f x = f (f x) in twice",
        "let rec map f xs = if null xs then [] else f (head xs) :: map f (tail xs) in map",
        "let rec fold f acc xs = if null xs then acc else fold f (f acc (head xs)) (tail xs) in fold",
        "let rec fact n = if n <= 1 then 1 else n * fact (n - 1) in fact 20",
        "fun p -> (snd p, fst p)",
        "let s x y z = x z (y z) in let k x y = x in s k k",
        "fun x -> let y = fun z -> x in y",
        "fun x -> let y = x in (y 1, y true)",
        "let pair x y = (x, y) in let p1 x = pair x x in let p2 x = p1 (p1 x) in p2",
        "1 :: 2 :: []",
        "(1 :: []) :: []",
        "fun f -> (f 1, f 2)",
        "fun x -> x x",
        "1 + true",
        "if 1 then 2 else 3",
        "if true then 1 else (1, 2)",
        "true :: 1 :: []",
        "let f x = y in f",
        "let = 3 in x",
        "fun x -> (x",
        "99999999999999999999",
        "f 1 )",
        "let rec f x = f in f",
    ];
    for src in programs {
        match check(src) {
            Ok(t) => println!("{src}\n    : {t}"),
            Err(e) => println!("{src}\n    ! {e}"),
        }
    }
}
