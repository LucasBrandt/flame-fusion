// Constants that types are made of: lengths, const arguments, discriminants. They are needed before
// there are types to check anything with, so this runs the tree as it is, `const fn`s included.
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::*;
use crate::codegen::float_limit;
use crate::infer::*;
use crate::names::{int_bits, is_signed};

const CLEVER: &str = "this constant is too clever to use in a type";
const FUEL: usize = 4_000_000;
const DEPTH: usize = 2000; // constants and functions in each other; rustc allows 128, unless told otherwise with `#![recursion_limit]`

#[derive(Clone, PartialEq, Debug)]
pub enum Val {
    Int(i128, String), // and its type, or "" while nobody has said; bools and chars, too
    Str(String),
    List(Vec<Val>), // arrays and tuples
    Data(String, String, Vec<(String, Val)>), // the type, the variant if it is an enum, the fields
    Mut(usize, Vec<String>), // a `&mut`: of which variable in `Room::vars`, and the way to the part of it
    Unseen, // a function, a closure, a float: nothing here looks into one
}

// Why there is no value.
pub enum Stop {
    Unknown, // it depends on a parameter
    Clever(usize),
    Deep(usize),
    Missing(usize, String),
    Sizeless(usize, String), // rustc's layout of this is not known here
    Unsaid, // what type a parameter of a function stands for has to come from the checker
    Return(Val),
    Break(String, Val),
    Continue(String),
}

type Out = Result<Val, Stop>;

// Whose code is being worked out.
#[derive(Clone, Copy)]
pub enum Body<'a> {
    Expr(&'a Expr, &'a str), // and its type, if that is known
    Const(&'a str, Option<&'a ConstAt>),
    Fn(usize),
}

// What the names around an expression stand for.
struct Room<'a> {
    env: &'a HashMap<String, Ty>, // type and const parameters
    vars: Vec<(String, Val)>,
    base: usize, // where those of this function begin; what is before may have been lent to it
    depth: usize,
    fuel: usize,
    known: Vec<(Ty, Ty)>, // the bounds of this function: a type, and the trait it has
    body: Body<'a>,
    unsaid: Vec<String>, // the type parameters of this function that are guesses in `env`, or not there at all
    asks: bool, // whether it is worth it to compile once more for the answer
}

impl<'a> Room<'a> {
    fn new(env: &'a HashMap<String, Ty>, body: Body<'a>) -> Room<'a> {
        Room { env, vars: Vec::new(), base: 0, depth: 0, fuel: FUEL, known: Vec::new(), body, unsaid: Vec::new(), asks: true }
    }

    // For something that this needs. A constant that needs itself would go on forever.
    fn deeper<'b>(&self, env: &'b HashMap<String, Ty>, body: Body<'b>, line: usize) -> Result<Room<'b>, Stop> {
        if self.depth > DEPTH { Err(Stop::Deep(line)) } else { Ok(Room { depth: self.depth + 1, asks: self.asks, ..Room::new(env, body) }) }
    }

    fn is_unsaid(&self, t: &Ty) -> bool {
        !self.unsaid.is_empty() && has_inside(t, &|x| matches!(x, Ty::Con(n, _) | Ty::Param(n) if self.unsaid.contains(n)))
    }

    fn find(&self, name: &str) -> Option<usize> {
        self.vars[self.base..].iter().rposition(|(n, _)| *n == *name).map(|i| i + self.base)
    }

    fn spot(&mut self, at: usize, steps: &[String]) -> Option<&mut Val> {
        let mut spot = &mut self.vars[at].1;
        for s in steps {
            spot = match spot {
                Val::List(items) => items.get_mut(s.trim_start_matches('_').parse::<usize>().unwrap_or(usize::MAX)),
                Val::Data(_, _, fields) => fields.iter_mut().find(|(n, _)| n == s).map(|(_, v)| v),
                _ => None,
            }?;
        }
        Some(spot)
    }

    // What is behind a `&mut`.
    fn settled(&mut self, v: Val, line: usize) -> Out {
        let mut v = v;
        while let Val::Mut(at, steps) = &v {
            v = self.spot(*at, steps).ok_or(Stop::Clever(line))?.clone();
        }
        Ok(v)
    }
}

pub fn unit_val() -> Val {
    Val::List(Vec::new())
}

fn int(n: i128) -> Val {
    Val::Int(n, String::new())
}

fn flag(b: bool) -> Val {
    Val::Int(b as i128, "bool".to_string())
}

pub fn wrap(n: i128, ty: &str) -> i128 {
    if !is_int(ty) || int_bits(ty) == 128 {
        return n;
    }
    let bits = int_bits(ty);
    let low = n & ((1i128 << bits) - 1);
    if is_signed(ty) && low >> (bits - 1) == 1 { low - (1i128 << bits) } else { low }
}

fn fits(n: Option<i128>, ty: &str, line: usize) -> Out {
    match n {
        Some(n) if wrap(n, ty) == n => Ok(Val::Int(n, ty.to_string())),
        _ => Err(Stop::Clever(line)),
    }
}

// The type of an enum's discriminants.
pub fn discr_type(repr: &[String]) -> String {
    repr.iter().find(|r| is_int(r)).cloned().unwrap_or("isize".to_string())
}

// Literals take the type of what they are put into.
fn typed(v: Val, t: &Ty) -> Val {
    match (v, t) {
        (Val::Int(n, had), Ty::Con(name, _)) if had.is_empty() && (is_int(name) || name == "bool" || name == "char") => Val::Int(wrap(n, name), name.clone()),
        (Val::List(items), Ty::Con(name, args)) if name == "tuple" && args.len() == items.len() => Val::List(items.into_iter().zip(args).map(|(v, t)| typed(v, t)).collect()),
        (Val::List(items), Ty::Con(name, args)) if name == "Array" || name == "Vec" => Val::List(items.into_iter().map(|v| typed(v, &args[0])).collect()),
        (v, Ty::Ref(t) | Ty::RefMut(t)) => typed(v, t),
        (v, _) => v,
    }
}

impl Cx {
    pub fn eval(&self, e: &Expr) -> i128 {
        self.constant_in(Body::Expr(e, "usize"), &self.env).unwrap_or_else(|| self.clever(e.line).unwrap_or(0))
    }

    // None if it depends on something not known yet.
    pub fn constant_in(&self, body: Body, env: &HashMap<String, Ty>) -> Option<i128> {
        let e = match body {
            Body::Expr(e, _) => e,
            Body::Const(name, _) => &self.const_vals[name],
            Body::Fn(_) => return None,
        };
        let mut room = Room::new(env, body);
        match self.value(e, &mut room) {
            Ok(Val::Int(n, _)) => Some(n),
            Ok(_) => self.clever(e.line),
            Err(Stop::Unknown) => None,
            Err(Stop::Missing(line, name)) if !self.waits() => die(line, &format!("`{}` is not a constant", name)),
            Err(Stop::Sizeless(line, what)) if !self.waits() => die(line, &format!("the size of {} depends on internals of rustc that Verneuil does not model", what)),
            Err(Stop::Clever(line)) => self.clever(line),
            Err(Stop::Deep(line)) => die(line, "this constant needs itself, or goes too deep"),
            Err(_) => self.clever(e.line),
        }
    }

    // The same for whoever does not need it, or not so much that it `asks` the checker.
    pub fn constant_if_plain(&self, e: &Expr, asks: bool) -> Option<i128> {
        self.constant_so_far(e, Body::Expr(e, ""), &self.env, asks)
    }

    pub fn constant_so_far(&self, e: &Expr, body: Body, env: &HashMap<String, Ty>, asks: bool) -> Option<i128> {
        let mut room = Room { asks, ..Room::new(env, body) };
        match self.value(e, &mut room) {
            Ok(Val::Int(n, _)) => Some(n),
            _ => None,
        }
    }

    // Is this only a try, and there will be another?
    fn waits(&self) -> bool {
        self.reading || self.noting.get()
    }

    // While signatures are read, a constant that cannot be worked out is kept for whoever needs it.
    fn clever(&self, line: usize) -> Option<i128> {
        if !self.waits() {
            die(line, CLEVER);
        }
        self.gave_up.set(true);
        None
    }

    fn number(&self, e: &Expr, room: &mut Room) -> Result<(i128, String), Stop> {
        match self.settled(e, room)? {
            Val::Int(n, t) => Ok((n, t)),
            Val::Data(t, variant, _) => self.discr_of(&t, &variant, e.line, room).map(|n| (n, String::new())),
            _ => Err(Stop::Clever(e.line)),
        }
    }

    // What the variants of an enum are as numbers.
    pub fn discriminants(&self, ty: &str) -> Vec<i128> {
        let mut out = Vec::new();
        if let Some(e) = self.enums.get(ty) {
            let ty = discr_type(&e.repr);
            let mut next = 0;
            for v in &e.variants {
                if let Some(d) = &v.discr {
                    next = wrap(self.constant_in(Body::Expr(d, &ty), &self.env).unwrap_or_else(|| self.clever(d.line).unwrap_or(0)), &ty);
                }
                out.push(next);
                next += 1;
            }
        }
        out
    }

    fn discr_of(&self, ty: &str, variant: &str, line: usize, room: &Room) -> Result<i128, Stop> {
        let def = self.enums.get(ty).ok_or(Stop::Clever(line))?;
        let at = def.variants.iter().position(|v| v.name == variant).ok_or(Stop::Clever(line))?;
        // From the last one before it that says what it is: another may well be made from this one.
        let said = def.variants[..=at].iter().rposition(|v| v.discr.is_some());
        let first = match said.and_then(|i| def.variants[i].discr.as_ref()) {
            Some(d) => {
                let none = HashMap::new();
                self.number(d, &mut room.deeper(&none, Body::Expr(d, &discr_type(&def.repr)), line)?)?.0
            }
            None => 0,
        };
        Ok(wrap(first + (at - said.unwrap_or(0)) as i128, &discr_type(&def.repr)))
    }

    fn settled(&self, e: &Expr, room: &mut Room) -> Out {
        let v = self.value(e, room)?;
        room.settled(v, e.line)
    }

    fn values(&self, list: &[Expr], room: &mut Room) -> Result<Vec<Val>, Stop> {
        let mut out = Vec::new();
        for e in list {
            out.push(self.value(e, room)?);
        }
        Ok(out)
    }

    fn value(&self, e: &Expr, room: &mut Room) -> Out {
        if room.fuel == 0 {
            die(e.line, "this constant takes too long to work out");
        }
        room.fuel -= 1;
        let clever = || Err(Stop::Clever(e.line));
        match &e.kind {
            ExprKind::Int(s, suffix) => {
                let digits = s.replace("_", "");
                for (lead, radix) in [("0x", 16), ("0b", 2), ("0o", 8)] {
                    if digits.starts_with(lead) {
                        return i128::from_str_radix(&digits[2..], radix).map(|n| Val::Int(n, suffix.clone())).map_err(|_| Stop::Unknown);
                    }
                }
                digits.parse().map(|n| Val::Int(n, suffix.clone())).map_err(|_| Stop::Unknown)
            }
            ExprKind::Bool(b) => Ok(flag(*b)),
            ExprKind::Char(c) => Ok(Val::Int(*c as i128, "char".to_string())),
            ExprKind::Str(s) => Ok(Val::Str(s.clone())),
            ExprKind::Binary(op, a, b) if op == "&&" || op == "||" => {
                let x = self.number(a, room)?.0;
                if (x != 0) == (op == "||") { Ok(flag(op == "||")) } else { Ok(flag(self.number(b, room)?.0 != 0)) }
            }
            ExprKind::Binary(op, a, b) if op == "==" || op == "!=" => {
                let (x, y) = (self.settled(a, room)?, self.settled(b, room)?);
                let same = match (&x, &y) {
                    (Val::Int(a, _), Val::Int(b, _)) => a == b,
                    (Val::Str(a), Val::Str(b)) => a == b,
                    _ => return clever(),
                };
                Ok(flag(same == (op == "==")))
            }
            ExprKind::Binary(op, a, b) => {
                let (x, t) = self.number(a, room)?;
                let (y, u) = self.number(b, room)?;
                self.arith(op, x, y, if t.is_empty() && op != "<<" && op != ">>" { &u } else { &t }, e.line)
            }
            ExprKind::Unary(op, a) if op == "-" => {
                let (x, t) = self.number(a, room)?;
                Ok(Val::Int(-x, t))
            }
            ExprKind::Unary(op, a) if op == "!" => {
                let (x, t) = self.number(a, room)?;
                if t == "bool" { Ok(flag(x == 0)) } else { Ok(Val::Int(if t.is_empty() { !x } else { wrap(!x, &t) }, t)) }
            }
            ExprKind::Unary(_, a) | ExprKind::Ref(false, a) => self.settled(a, room),
            ExprKind::Ref(true, a) => self.place(a, room).map(|(at, steps)| Val::Mut(at, steps)),
            ExprKind::Cast(a, t) => {
                let name = con_name(&self.lower_in(t, room.env));
                if is_float(&name) {
                    return clever();
                }
                if !is_int(&name) && name != "char" {
                    return self.value(a, room);
                }
                let (x, _) = self.number(a, room)?;
                Ok(Val::Int(wrap(x, &name), name))
            }
            ExprKind::Closure(_, _, _) | ExprKind::Float(_) => Ok(Val::Unseen),
            ExprKind::Tuple(items) => Ok(Val::List(self.values(items, room)?)),
            ExprKind::Array(items, false) => Ok(Val::List(self.values(items, room)?)),
            ExprKind::Repeat(x, n, false) => {
                let (n, _) = self.number(n, room)?;
                if n > 1 << 20 {
                    return clever();
                }
                Ok(Val::List(vec![self.value(x, room)?; n as usize]))
            }
            ExprKind::Struct(p, fields, base) => {
                let (ty, variant) = self.made_by(p, room.env);
                let mut out = match base {
                    Some(b) => match self.value(b, room)? {
                        Val::Data(_, _, have) => have,
                        _ => return clever(),
                    },
                    None => Vec::new(),
                };
                for f in fields {
                    let v = self.value(&f.value, room)?;
                    out.retain(|(n, _)| *n != f.name);
                    out.push((f.name.clone(), self.as_field(&ty, &f.name, v)));
                }
                Ok(Val::Data(ty, variant, out))
            }
            ExprKind::Field(x, name) => match self.settled(x, room)? {
                Val::List(items) => items.get(name.trim_start_matches('_').parse::<usize>().unwrap_or(usize::MAX)).cloned().ok_or(Stop::Clever(e.line)),
                Val::Data(of, _, fields) if self.structs.get(&of).is_some_and(|d| d.is_union) => {
                    // What was written as a `usize` can be read as one.
                    let d = &self.structs[&of];
                    let ty = |f: &str| d.fields.iter().find(|x| x.name == f).map(|x| show(&x.ty));
                    match fields.into_iter().next() {
                        Some((n, v)) if n == *name || ty(&n).is_some() && ty(&n) == ty(name) => Ok(v),
                        _ => clever(),
                    }
                }
                Val::Data(_, _, fields) => fields.into_iter().find(|(n, _)| n == name).map(|(_, v)| v).ok_or(Stop::Clever(e.line)),
                _ => clever(),
            },
            ExprKind::Index(x, i) => {
                let list = self.settled(x, room)?;
                let (i, _) = self.number(i, room)?;
                match list {
                    Val::List(items) => items.get(i as usize).cloned().ok_or(Stop::Clever(e.line)),
                    _ => clever(),
                }
            }
            ExprKind::Block(b) => self.run_block(b, room),
            ExprKind::Labeled(label, b) => match self.run_block(b, room) {
                Err(Stop::Break(l, v)) if l == *label => Ok(v),
                other => other,
            },
            ExprKind::If(c, then, els) => {
                let mark = room.vars.len();
                let yes = self.holds(c, room)?;
                let out = if yes { self.run_block(then, room) } else { Ok(unit_val()) };
                room.vars.truncate(mark);
                match els {
                    Some(x) if !yes => self.value(x, room),
                    _ => out,
                }
            }
            ExprKind::Match(x, arms) => {
                let v = self.value(x, room)?;
                for arm in arms {
                    let mark = room.vars.len();
                    if self.fits_pat(&arm.pat, &v, room)? && match &arm.guard { Some(g) => self.holds(g, room)?, None => true } {
                        let out = self.value(&arm.body, room);
                        room.vars.truncate(mark);
                        return out;
                    }
                    room.vars.truncate(mark);
                }
                clever()
            }
            ExprKind::While(label, c, b) => loop {
                let mark = room.vars.len();
                if !self.holds(c, room)? {
                    return Ok(unit_val());
                }
                let out = self.run_block(b, room);
                room.vars.truncate(mark);
                if let Some(v) = around(out, label)? {
                    return Ok(v);
                }
            },
            ExprKind::Loop(label, b) => loop {
                let out = self.run_block(b, room);
                if let Some(v) = around(out, label)? {
                    return Ok(v);
                }
            },
            ExprKind::Return(x) => {
                let v = match x {
                    Some(x) => self.value(x, room)?,
                    None => unit_val(),
                };
                Err(Stop::Return(v))
            }
            ExprKind::Break(label, x) => {
                let v = match x {
                    Some(x) => self.value(x, room)?,
                    None => unit_val(),
                };
                Err(Stop::Break(label.clone(), v))
            }
            ExprKind::Continue(label) => Err(Stop::Continue(label.clone())),
            ExprKind::Assign(op, place, x) => {
                let v = self.value(x, room)?;
                let v = if op == "=" { v } else {
                    let (Val::Int(y, u), (old, t)) = (v, self.number(place, room)?) else { return clever() };
                    self.arith(&op[..op.len() - 1], old, y, if t.is_empty() { &u } else { &t }, e.line)?
                };
                let (at, steps) = self.place(place, room)?;
                let spot = room.spot(at, &steps).ok_or(Stop::Clever(e.line))?;
                *spot = match (v, &*spot) {
                    (Val::Int(n, t), Val::Int(_, had)) if t.is_empty() => Val::Int(n, had.clone()),
                    (v, _) => v,
                };
                Ok(unit_val())
            }
            // What fails in here would not have compiled.
            ExprKind::Macro(name, _) if name.trim_start_matches("debug_").starts_with("assert") => Ok(unit_val()),
            ExprKind::Path(p) => self.named(e, p, room),
            ExprKind::Call(f, args) => match &f.kind {
                ExprKind::Path(p) => self.called(e, f.id, p, args, room),
                _ => clever(),
            },
            ExprKind::Method(recv, name, _, args) => self.method_value(e, recv, name, args, room),
            _ => clever(),
        }
    }

    fn holds(&self, e: &Expr, room: &mut Room) -> Result<bool, Stop> {
        match &e.kind {
            ExprKind::Let(p, x) => {
                let v = self.value(x, room)?;
                self.fits_pat(p, &v, room)
            }
            ExprKind::Binary(op, a, b) if op == "&&" => Ok(self.holds(a, room)? && self.holds(b, room)?),
            _ => Ok(self.number(e, room)?.0 != 0),
        }
    }

    // The variable a place is in, and the way there. What is no place gets a variable that nobody can name.
    fn place(&self, place: &Expr, room: &mut Room) -> Result<(usize, Vec<String>), Stop> {
        match &place.kind {
            ExprKind::Path(p) if p.segs.len() == 1 && room.find(&p.segs[0]).is_some() => Ok((room.find(&p.segs[0]).unwrap(), Vec::new())),
            ExprKind::Unary(op, x) if op == "*" => self.behind(x, room),
            ExprKind::Field(x, name) => {
                let (at, mut steps) = self.behind(x, room)?;
                steps.push(name.clone());
                Ok((at, steps))
            }
            ExprKind::Index(x, i) => {
                let i = self.number(i, room)?.0.to_string();
                let (at, mut steps) = self.behind(x, room)?;
                steps.push(i);
                Ok((at, steps))
            }
            _ => {
                let v = self.value(place, room)?;
                room.vars.push((String::new(), v));
                Ok((room.vars.len() - 1, Vec::new()))
            }
        }
    }

    // The same, and if there is a `&mut`, what that leads to.
    fn behind(&self, place: &Expr, room: &mut Room) -> Result<(usize, Vec<String>), Stop> {
        let mut found = self.place(place, room)?;
        while let Some(Val::Mut(at, steps)) = room.spot(found.0, &found.1) {
            found = (*at, steps.clone());
        }
        Ok(found)
    }

    fn run_block(&self, b: &Block, room: &mut Room) -> Out {
        let mark = room.vars.len();
        for s in &b.stmts {
            match s {
                Stmt::Let(pat, ty, Some(init), els) => {
                    let mut v = self.value(init, room)?;
                    if let Some(t) = ty {
                        v = typed(v, &self.lower_in(t, room.env));
                    }
                    if !self.fits_pat(pat, &v, room)? {
                        match els {
                            Some(b) => return self.run_block(b, room),
                            None => return Err(Stop::Clever(pat.line)),
                        }
                    }
                }
                Stmt::Let(pat, ty, None, _) => {
                    if let PatKind::Bind(n, _, _, _) = &pat.kind {
                        let empty = ty.as_ref().map(|t| typed(int(0), &self.lower_in(t, room.env))).unwrap_or(int(0));
                        room.vars.push((n.clone(), empty));
                    }
                }
                Stmt::Expr(e) => {
                    self.value(e, room)?;
                }
            }
        }
        let out = match &b.tail {
            Some(e) => self.value(e, room)?,
            None => unit_val(),
        };
        room.vars.truncate(mark);
        Ok(out)
    }

    fn arith(&self, op: &str, x: i128, y: i128, t: &str, line: usize) -> Out {
        let small = || u32::try_from(y).ok().filter(|n| *n < 128);
        match op {
            "+" => fits(x.checked_add(y), t, line),
            "-" => fits(x.checked_sub(y), t, line),
            "*" => fits(x.checked_mul(y), t, line),
            "/" => fits(x.checked_div(y), t, line),
            "%" => fits(x.checked_rem(y), t, line),
            "<<" => match small() {
                Some(n) => Ok(Val::Int(wrap(if n > 126 && x > 0 { return Err(Stop::Unknown) } else { x << n }, t), t.to_string())),
                None => Err(Stop::Clever(line)),
            },
            ">>" => match small() {
                Some(n) => Ok(Val::Int(x >> n, t.to_string())),
                None => Err(Stop::Clever(line)),
            },
            "&" => Ok(Val::Int(x & y, t.to_string())),
            "|" => Ok(Val::Int(x | y, t.to_string())),
            "^" => Ok(Val::Int(x ^ y, t.to_string())),
            "<" => Ok(flag(x < y)),
            ">" => Ok(flag(x > y)),
            "<=" => Ok(flag(x <= y)),
            ">=" => Ok(flag(x >= y)),
            _ => Err(Stop::Clever(line)),
        }
    }

    // The type and the variant that a path to a constructor names.
    fn made_by(&self, p: &Path, env: &HashMap<String, Ty>) -> (String, String) {
        let last = p.canon[p.canon.len() - 1].clone();
        if let (1, "Some" | "None" | "Ok" | "Err") = (p.canon.len(), last.as_str()) {
            return (if last == "Some" || last == "None" { "Option" } else { "Result" }.to_string(), last);
        }
        let owner = match &p.owner {
            Some(t) => con_name(&self.lower_in(t, env)),
            None if p.canon.len() > 1 => con_name(&self.lower_in(&con(&p.canon[p.canon.len() - 2]), env)),
            None => return (con_name(&self.lower_in(&con(&last), env)), String::new()),
        };
        if self.enums.contains_key(&owner) { (owner, last) } else { (last, String::new()) }
    }

    fn as_field(&self, ty: &str, name: &str, v: Val) -> Val {
        match self.structs.get(ty).and_then(|s| s.fields.iter().find(|f| f.name == name)) {
            Some(f) => typed(v, &self.lower_in(&f.ty, &HashMap::new())),
            None => v,
        }
    }

    // A constant, a variable, a parameter or a variant without fields.
    fn named(&self, e: &Expr, p: &Path, room: &mut Room) -> Out {
        let name = &p.canon[p.canon.len() - 1];
        if p.segs.len() == 1 {
            if let Some(at) = room.find(&p.segs[0]) {
                return Ok(room.vars[at].1.clone());
            }
        }
        match room.env.get(name).map(con_name) {
            Some(n) if n.starts_with('#') => {
                return match &n[1..] {
                    "true" => Ok(flag(true)),
                    "false" => Ok(flag(false)),
                    digits => digits.parse().map(int).map_err(|_| Stop::Unknown),
                };
            }
            Some(_) if p.canon.len() == 1 => return Err(if room.unsaid.contains(name) { self.unsaid(room) } else { Stop::Unknown }),
            _ => {}
        }
        if p.canon.len() > 1 {
            let owner = match &p.owner {
                Some(t) => self.lower_in(t, room.env),
                None => self.lower_in(&Ty::Con(p.canon[p.canon.len() - 2].clone(), p.owner_gens.clone()), room.env),
            };
            if p.owner.as_ref().is_some_and(|t| room.is_unsaid(t)) || p.owner.is_none() && room.unsaid.contains(&p.canon[p.canon.len() - 2]) {
                return Err(self.unsaid(room));
            }
            // `T::VALUE` with a `T: MultipleOf<Second, u32>`
            let by = room.known.iter().find(|(t, b)| *t == owner && self.has_const(&con_name(b), name)).map(|k| k.1.clone());
            let written = &p.canon[p.canon.len() - 2];
            let by = by.or(if p.owner.is_some() && self.has_const(written, name) { Some(Ty::Con(written.clone(), p.owner_gens.clone())) } else { None });
            match &self.shallow(&owner) {
                _ if by.is_some() => {}
                Ty::Param(_) | Ty::Proj(_, _, _) => return Err(Stop::Unknown),
                Ty::Con(n, _) if n == "char" && name.starts_with("MAX_LEN_UTF") => return Ok(Val::Int(if name.ends_with("16") { 2 } else { 4 }, "usize".to_string())),
                Ty::Con(n, _) if is_int(n) && ["BITS", "MAX", "MIN"].contains(&name.as_str()) => {
                    let bits = int_bits(n);
                    return match name.as_str() {
                        "BITS" => Ok(Val::Int(bits as i128, "u32".to_string())),
                        "MAX" if n == "u128" => Err(Stop::Unknown),
                        "MAX" => Ok(Val::Int(if bits == 128 { i128::MAX } else { (1i128 << (bits - is_signed(n) as u32)) - 1 }, n.clone())),
                        _ => Ok(Val::Int(if !is_signed(n) { 0 } else if bits == 128 { i128::MIN } else { -(1i128 << (bits - 1)) }, n.clone())),
                    };
                }
                Ty::Con(n, _) if is_float(n) && float_limit(n == "f32", name).parse::<i128>().is_ok() => return Ok(int(float_limit(n == "f32", name).parse().unwrap())),
                Ty::Con(n, _) if self.enums.get(n).is_some_and(|d| d.variants.iter().any(|v| v.name == *name)) => return Ok(Val::Data(n.clone(), name.clone(), Vec::new())),
                _ => {}
            }
            if let Some(at) = self.const_at(&owner, name, by.as_ref(), e.id) {
                let env = self.const_env(&at, &owner);
                let v = self.const_vals.get(&at.key).ok_or(if at.in_trait { Stop::Unknown } else { Stop::Clever(e.line) })?;
                // Once for each type: `T::NUM + 1` asks the types within the type, and whoever asks about one asks about the next.
                // (Not if it has a closure in it, or a future: how large one is may come out later.)
                let settled = !self.reading && !matches!(v.kind, ExprKind::Int(_, _)) && is_closed(&owner) && !has_inside(&owner, &|x| is_mark(x, "closure") || is_mark(x, "Future"));
                let question = if settled { format!("{}|{}{}", at.key, show(&owner), if at.in_trait { at.trait_args.iter().map(|a| format!("|{}", show(a))).collect() } else { String::new() }) } else { String::new() };
                if let (true, Some(v)) = (settled, self.worked_out.borrow().get(&question)) {
                    return Ok(v.clone());
                }
                let v = self.value(v, &mut room.deeper(&env, Body::Const(&at.key, Some(&at)), e.line)?)?;
                let v = self.consts.get(&at.key).map(|t| typed(v.clone(), t)).unwrap_or(v);
                if settled && !lends(&v) {
                    self.worked_out.borrow_mut().insert(question, v.clone());
                }
                return Ok(v);
            }
        }
        if let Some(v) = self.const_vals.get(name) {
            let none = HashMap::new();
            let v = self.value(v, &mut room.deeper(&none, Body::Const(name, None), e.line)?)?;
            return Ok(self.consts.get(name).map(|t| typed(v.clone(), t)).unwrap_or(v));
        }
        if name == "None" {
            return Ok(Val::Data("Option".to_string(), name.clone(), Vec::new()));
        }
        if self.structs.contains_key(name) {
            return Ok(Val::Data(name.clone(), String::new(), Vec::new()));
        }
        let is_fn = if p.canon.len() == 1 { self.fns.contains_key(name) || ["Some", "Ok", "Err"].contains(&name.as_str()) } else {
            let owner = p.owner.clone().unwrap_or_else(|| con(&p.canon[p.canon.len() - 2]));
            self.trait_methods.contains_key(name) || !self.under(&con_name(&self.lower_in(&owner, room.env)), name).is_empty()
        };
        if is_fn { Ok(Val::Unseen) } else { Err(Stop::Missing(e.line, name.clone())) }
    }

    fn measure(&self, t: &Ty, sizes: bool, line: usize) -> Out {
        if has_open(t) {
            return Err(Stop::Unknown);
        }
        let l = self.layout_of(t).map_err(|what| Stop::Sizeless(line, format!("`{}`", what)))?;
        if let Some(what) = self.made_up(t) {
            return Err(Stop::Sizeless(line, what.to_string()));
        }
        Ok(Val::Int(if sizes { l.size } else { l.align } as i128, "usize".to_string()))
    }

    // What the checker knows about a call in here, if it has been asked.
    fn said_of(&self, at: usize, room: &Room) -> Option<&Callee> {
        if self.said.is_empty() { None } else { self.said.get(&self.body_key(room))?.get(&at) }
    }

    fn body_key(&self, room: &Room) -> String {
        let mut env: Vec<String> = room.env.iter().map(|(k, t)| format!("{} {}", k, show(t))).collect();
        env.sort();
        match room.body {
            Body::Expr(e, _) => format!("{}", e.id),
            Body::Const(name, _) => format!("const {}|{}", name, env.join(",")),
            Body::Fn(id) => format!("fn {}|{}", id - self.own_from.min(id), env.join(",")),
        }
    }

    // Has it asked, or says that nobody knows.
    fn unsaid(&self, room: &Room) -> Stop {
        if room.asks && !self.reading && room.unsaid.is_empty() && !room.env.values().any(has_open) {
            let what = match room.body {
                Body::Expr(e, ty) => Asked::Expr(e.clone(), ty.to_string()),
                Body::Const(name, at) => Asked::Const(name.to_string(), at.cloned()),
                Body::Fn(id) if id < self.own_from => return Stop::Unsaid,
                Body::Fn(id) => Asked::Fn(id - self.own_from),
            };
            self.ask(Wanted { key: self.body_key(room), what, env: room.env.clone(), moved: 0, needed: true, failed: false });
        }
        Stop::Unsaid
    }

    fn called(&self, e: &Expr, f: usize, p: &Path, args: &[Expr], room: &mut Room) -> Out {
        let name = p.canon[p.canon.len() - 1].as_str();
        if args.is_empty() && !p.gens.is_empty() && ["size_of", "align_of", "min_align_of"].contains(&name) {
            if room.is_unsaid(&p.gens[0]) {
                return Err(self.unsaid(room));
            }
            return self.measure(&self.lower_in(&p.gens[0], room.env), name == "size_of", e.line);
        }
        let said = self.said_of(f, room);
        if args.len() == 1 && ["size_of_val", "align_of_val"].contains(&name) && !self.const_fns.contains_key(name) {
            let Some(c) = said else { return Err(self.unsaid(room)) };
            let sizes = name == "size_of_val";
            return match (&c.args[0], sizes) {
                (Ty::Con(n, _), true) if n == "str" => match self.settled(&args[0], room)? {
                    Val::Str(s) => Ok(Val::Int(s.len() as i128, "usize".to_string())),
                    _ => Err(Stop::Clever(e.line)),
                },
                (t, true) if is_slice(t) => match (self.settled(&args[0], room)?, self.measure(&payload(t)[0], true, e.line)?) {
                    (Val::List(l), Val::Int(n, u)) => Ok(Val::Int(n * l.len() as i128, u)),
                    _ => Err(Stop::Clever(e.line)),
                },
                (t, _) => self.measure(t, sizes, e.line),
            };
        }
        if name == "assert_unchecked" {
            return Ok(unit_val());
        }
        let vals = self.values(args, room)?;
        if let (Some(big), [Val::List(bytes)]) = (match name { "from_be_bytes" => Some(true), "from_le_bytes" | "from_ne_bytes" => Some(false), _ => None }, vals.as_slice()) {
            // `u32::from_be_bytes([0, 1, 2, 3])`
            let mut n = 0i128;
            for i in 0..bytes.len() {
                let Val::Int(b, _) = &bytes[if big { i } else { bytes.len() - 1 - i }] else { return Err(Stop::Clever(e.line)) };
                n = n << 8 | *b;
            }
            let of = p.canon[p.canon.len().saturating_sub(2)].as_str();
            let of = con_name(&self.shallow(&self.lower_in(&con(of), room.env)));
            if n < 0 && of == "u128" {
                return Err(Stop::Clever(e.line)); // too large for a Val
            }
            return if is_int(&of) { Ok(Val::Int(wrap(n, &of), of)) } else { Err(Stop::Clever(e.line)) };
        }
        if let (true, [Val::Mut(at, steps), new]) = (["replace", "swap"].contains(&name) && !self.const_fns.contains_key(name), vals.as_slice()) {
            // std::mem's
            let now = room.settled(new.clone(), e.line)?;
            let old = std::mem::replace(room.spot(*at, steps).ok_or(Stop::Clever(e.line))?, now);
            return if let (Val::Mut(at, steps), "swap") = (new, name) {
                *room.spot(*at, steps).ok_or(Stop::Clever(e.line))? = old;
                Ok(unit_val())
            } else {
                Ok(old)
            };
        }
        if let (true, Some(Val::Int(n, _))) = (name.ends_with("is_nought"), vals.first()) {
            return Ok(flag(*n == 0)); // what NonZero::new asks, in src/std/num.rs
        }
        let whole = match &p.owner {
            Some(t) => self.lower_in(t, room.env),
            None if p.canon.len() > 1 => self.lower_in(&Ty::Con(p.canon[p.canon.len() - 2].clone(), p.owner_gens.clone()), room.env),
            None => con(""),
        };
        let owner = con_name(&whole);
        if let ("std::Duration", [Val::Int(n, _)]) = (owner.as_str(), vals.as_slice()) {
            let each = match name {
                "from_secs" => 1_000_000_000,
                "from_millis" => 1_000_000,
                "from_micros" => 1000,
                "from_nanos" => 1,
                _ => 0, // that is written in Rust
            };
            if each > 0 {
                return Ok(Val::Data(owner, String::new(), vec![("ns".to_string(), Val::Int(n * each, "u128".to_string()))]));
            }
        }
        if let (true, Some(Ty::Con(own, _))) = (p.canon == ["Self"], room.env.get("Self")) {
            let fields = vals.into_iter().enumerate().map(|(i, v)| (format!("_{}", i), self.as_field(own, &format!("_{}", i), v))).collect();
            return Ok(Val::Data(own.clone(), String::new(), fields));
        }
        // `Some(3)`, `Meters(5)`
        let variant = self.enums.get(&owner).is_some_and(|d| d.variants.iter().any(|v| v.name == name));
        if variant || p.canon.len() == 1 && self.structs.contains_key(name) || ["Some", "Ok", "Err"].contains(&name) {
            let (ty, variant) = self.made_by(p, room.env);
            let fields = vals.into_iter().enumerate().map(|(i, v)| (format!("_{}", i), self.as_field(&ty, &format!("_{}", i), v))).collect();
            return Ok(Val::Data(ty, variant, fields));
        }
        if let Some(c) = said {
            let f = Rc::clone(&self.defs[c.sig]);
            return if f.is_const { self.run_fn(&f, c.sig, vals, &self.env_of(c), Vec::new(), room, e.line) } else { Err(Stop::Clever(e.line)) };
        }
        let mut env = HashMap::new();
        let mut id = None;
        let f = if owner.is_empty() || self.const_fns.contains_key(name) && self.under(&owner, name).is_empty() {
            self.const_fns.get(name).cloned()
        } else {
            let ids = self.under(&owner, name);
            id = ids.iter().find(|i| self.defs[**i].is_const).or(ids.first()).copied();
            id.map(|id| {
                self.matches(&self.sigs[id].self_ty, &whole, &mut env); // `impl<const MIN: u8> Ranged<MIN>`
                Rc::clone(&self.defs[id])
            })
        };
        let f = f.filter(|f| f.is_const).ok_or(Stop::Clever(e.line))?;
        for (g, t) in f.generics.iter().zip(&p.gens) {
            if !is_con(t, "_") && !room.is_unsaid(t) {
                env.insert(g.name.clone(), self.lower_in(t, room.env));
            }
        }
        let own = |g: &String| g != "Self" && !g.starts_with('?');
        let mut unsaid: Vec<String> = f.generics.iter().map(|g| &g.name).chain(id.iter().flat_map(|id| &self.sigs[*id].generics)).filter(|g| own(g) && !env.contains_key(*g)).cloned().collect();
        // What the arguments say: `per(Second)` for a `fn per<T>(larger: T)`, `sorted([3, 1])` for `sorted<const N: usize>(a: [u8; N])`.
        for (i, (param, v)) in f.params.iter().zip(&vals).enumerate() {
            if let Some(t) = &param.ty {
                let v = room.settled(v.clone(), e.line)?;
                let had = env.len();
                said_by(t, &v, &f.generics, &mut env);
                // Mostly that is a guess: a reference is what it leads to here, and a `W<u8>` is a `W`.
                if env.len() > had && f.self_kind == SelfKind::Static && self.says_type(&args[i], room) {
                    unsaid.retain(|g| !is_con(t, g));
                }
            }
        }
        // (How long an array is, is no guess.)
        unsaid.retain(|g| !env.get(g).is_some_and(|t| con_name(t).starts_with('#')));
        if let Some(t) = room.env.get("Self").filter(|_| p.segs[0] == "Self") {
            env.insert("Self".to_string(), t.clone());
            if room.unsaid.contains(&"Self".to_string()) {
                unsaid.push("Self".to_string());
            }
        } else if !owner.is_empty() {
            env.insert("Self".to_string(), whole);
        }
        // And what the caller has been promised about them: `T: MultipleOf<U, Output>` says what U is.
        for g in &f.generics {
            let Some(t) = env.get(&g.name).cloned() else { continue };
            for b in &g.bounds {
                let Some((_, have)) = room.known.iter().find(|(k, h)| *k == t && con_name(h) == con_name(b)) else { continue };
                for (want, have) in payload(b).iter().zip(payload(have)) {
                    let name = con_name(want);
                    if !env.contains_key(&name) && f.generics.iter().any(|g| g.name == name) {
                        env.insert(name, have);
                    }
                }
            }
        }
        for g in &unsaid {
            env.entry(g.clone()).or_insert_with(|| Ty::Param(g.clone())); // and not a constant or a type of that name
        }
        let id = id.or_else(|| self.fns.get(name).copied()).unwrap_or(0);
        self.run_fn(&f, id, vals, &env, unsaid, room, e.line)
    }

    // Is what this is all that there is to say about its type? `Second`, for a `struct Second;`, and `5u8`.
    fn says_type(&self, e: &Expr, room: &Room) -> bool {
        match &e.kind {
            ExprKind::Int(_, suffix) => !suffix.is_empty(),
            ExprKind::Bool(_) | ExprKind::Char(_) => true,
            ExprKind::Path(p) => p.canon.len() == 1 && room.find(&p.segs[0]).is_none() && !self.const_vals.contains_key(&p.canon[0]) && self.structs.get(&p.canon[0]).is_some_and(|s| s.generics.is_empty()),
            _ => false,
        }
    }

    fn env_of(&self, c: &Callee) -> HashMap<String, Ty> {
        let sig = &self.sigs[c.sig];
        sig.generics.iter().cloned().zip(c.args.iter().cloned()).chain(if sig.owner.is_empty() { None } else { Some(("Self".to_string(), c.self_ty.clone())) }).collect()
    }

    fn run_fn(&self, f: &FnDef, id: usize, args: Vec<Val>, env: &HashMap<String, Ty>, unsaid: Vec<String>, room: &mut Room, line: usize) -> Out {
        let mut inner = room.deeper(env, Body::Fn(id), line)?;
        inner.unsaid = unsaid;
        inner.fuel = room.fuel;
        inner.base = room.vars.len();
        inner.vars = std::mem::take(&mut room.vars);
        for g in &f.generics {
            if let Some(t) = env.get(&g.name) {
                inner.known.extend(g.bounds.iter().map(|b| (t.clone(), self.lower_in(b, env))));
            }
        }
        let mut args = args.into_iter();
        if f.self_kind != SelfKind::Static {
            inner.vars.push(("self".to_string(), args.next().ok_or(Stop::Clever(line))?));
        }
        for (param, v) in f.params.iter().zip(args) {
            let v = match &param.ty {
                Some(t) => typed(v, &self.lower_in(t, env)),
                None => v,
            };
            self.fits_pat(&param.pat, &v, &mut inner)?;
        }
        let body = f.body.as_ref().ok_or(Stop::Clever(line))?;
        let out = match self.run_block(body, &mut inner) {
            Err(Stop::Return(v)) => Ok(v),
            Err(Stop::Unsaid) => Err(self.unsaid(room)),
            other => other,
        };
        room.fuel = inner.fuel;
        inner.vars.truncate(inner.base);
        room.vars = inner.vars;
        out.map(|v| typed(v, &self.lower_in(&f.ret, env)))
    }

    fn method_value(&self, e: &Expr, recv: &Expr, name: &str, args: &[Expr], room: &mut Room) -> Out {
        if let (ExprKind::Path(p), "ilog10") = (&recv.kind, name) {
            // `u128::MAX`, which an i128 cannot hold.
            if p.owner.is_none() && p.canon.len() == 2 && p.canon[1] == "MAX" && con_name(&self.shallow(&self.lower_in(&con(&p.canon[0]), room.env))) == "u128" {
                return Ok(Val::Int(38, "u32".to_string()));
            }
        }
        let x = self.settled(recv, room)?;
        let usize = |n: usize| Ok(Val::Int(n as i128, "usize".to_string()));
        if let (Val::Data(ty, _, f), true) = (&x, args.is_empty()) {
            if let ("std::Duration", [(_, Val::Int(ns, _))]) = (ty.as_str(), &f[..]) {
                let found = match name {
                    "as_secs" => Some((ns / 1_000_000_000, "u64")),
                    "as_millis" => Some((ns / 1_000_000, "u128")),
                    "as_micros" => Some((ns / 1000, "u128")),
                    "as_nanos" => Some((*ns, "u128")),
                    "subsec_millis" => Some((ns / 1_000_000 % 1000, "u32")),
                    "subsec_micros" => Some((ns / 1000 % 1_000_000, "u32")),
                    "subsec_nanos" => Some((ns % 1_000_000_000, "u32")),
                    _ => None,
                };
                if let Some((n, t)) = found {
                    return Ok(Val::Int(n, t.to_string()));
                }
            }
        }
        if let Val::Data(ty, _, _) = &x {
            if let Some((id, f)) = self.under(ty, name).iter().map(|id| (*id, Rc::clone(&self.defs[*id]))).find(|f| f.1.is_const) {
                let said = self.said_of(e.id, room);
                let id = said.map_or(id, |c| c.sig);
                let mut env = said.map(|c| self.env_of(c)).unwrap_or_else(|| [("Self".to_string(), con(ty))].into_iter().collect());
                let mut unsaid: Vec<String> = if said.is_some() { Vec::new() } else { self.sigs[id].generics.clone() };
                env.extend(unsaid.iter().map(|g| (g.clone(), Ty::Param(g.clone()))));
                if said.is_none() && self.sigs[id].n_impl > 0 {
                    unsaid.push("Self".to_string());
                }
                let me = if f.self_kind == SelfKind::Mut { self.behind(recv, room).map(|(at, steps)| Val::Mut(at, steps))? } else { x };
                let mut all = vec![me];
                all.extend(self.values(args, room)?);
                return self.run_fn(&f, id, all, &env, unsaid, room, e.line);
            }
        }
        let vals = self.values(args, room)?;
        let (x, t) = match (x, name) {
            (Val::Str(s), "len") => return usize(s.len()),
            (Val::Str(s), "is_empty") => return Ok(flag(s.is_empty())),
            (Val::Str(s), "as_bytes") => return Ok(Val::List(s.bytes().map(|b| Val::Int(b as i128, "u8".to_string())).collect())),
            (Val::List(l), "len") => return usize(l.len()),
            (Val::List(l), "is_empty") => return Ok(flag(l.is_empty())),
            (Val::Data(_, v, mut f), "unwrap" | "expect") if v == "Some" || v == "Ok" => return Ok(f.remove(0).1),
            (Val::Data(ty, _, mut f), "get") if ty.ends_with("NonZero") && f.len() == 1 => return Ok(f.remove(0).1),
            (Val::Data(_, v, _), "is_some" | "is_ok") => return Ok(flag(v == "Some" || v == "Ok")),
            (Val::Data(_, v, _), "is_none" | "is_err") => return Ok(flag(v == "None" || v == "Err")),
            (Val::Int(n, t), _) => (n, t),
            _ => return Err(Stop::Clever(e.line)),
        };
        let y = match vals.first() {
            Some(Val::Int(n, _)) => *n,
            None => 0,
            _ => return Err(Stop::Clever(e.line)),
        };
        let counted = |n: u32| Ok(Val::Int(n as i128, "u32".to_string()));
        let same = |n: Option<i128>| fits(n, &t, e.line);
        let bits = if is_int(&t) { int_bits(&t) } else { 0 };
        match name {
            "ilog10" if x > 0 => counted(x.to_string().len() as u32 - 1),
            "ilog2" if x > 0 => counted(127 - x.leading_zeros()),
            "pow" => same(u32::try_from(y).ok().and_then(|n| x.checked_pow(n))),
            "count_ones" if x >= 0 => counted(x.count_ones()),
            "trailing_zeros" if x > 0 => counted(x.trailing_zeros()),
            "leading_zeros" if x >= 0 && bits > 0 => counted(x.leading_zeros() + bits - 128),
            "is_power_of_two" if x >= 0 => Ok(flag(x.count_ones() == 1)),
            "next_power_of_two" if x >= 0 => same(Some((x as u128).next_power_of_two() as i128)),
            "div_ceil" if y > 0 && x >= 0 => same(Some((x + y - 1) / y)),
            "next_multiple_of" if y > 0 && x >= 0 => same(Some((x + y - 1) / y * y)),
            "abs" => same(x.checked_abs()),
            "unsigned_abs" if is_signed(&t) && bits < 128 => Ok(Val::Int(x.abs(), t.replacen('i', "u", 1))),
            "to_be_bytes" | "to_le_bytes" if bits > 0 && x >= 0 => {
                let mut bytes: Vec<Val> = (0..bits / 8).map(|i| Val::Int(x >> (i * 8) & 255, "u8".to_string())).collect();
                if name == "to_be_bytes" {
                    bytes.reverse();
                }
                Ok(Val::List(bytes))
            }
            "cast_unsigned" if is_signed(&t) && bits < 128 => Ok(Val::Int(if x < 0 { x + (1i128 << bits) } else { x }, t.replacen('i', "u", 1))),
            "cast_signed" if is_int(&t) && !is_signed(&t) && bits < 128 => {
                let signed = t.replacen('u', "i", 1);
                Ok(Val::Int(wrap(x, &signed), signed))
            }
            "abs_diff" => Ok(Val::Int((x - y).abs(), t.replace('i', "u").replace("uuze", "usize"))),
            "rem_euclid" if y != 0 => same(Some(x.rem_euclid(y))),
            "div_euclid" if y != 0 => same(Some(x.div_euclid(y))),
            "wrapping_add" if bits > 0 && bits < 128 => Ok(Val::Int(wrap(x + y, &t), t)),
            "wrapping_sub" if bits > 0 && bits < 128 => Ok(Val::Int(wrap(x - y, &t), t)),
            "wrapping_mul" if bits > 0 && bits < 64 => Ok(Val::Int(wrap(x * y, &t), t)),
            "saturating_sub" if !is_signed(&t) => Ok(Val::Int((x - y).max(0), t)),
            "eq" => Ok(flag(x == y)),
            "is_ascii_digit" => Ok(flag((48..58).contains(&x))),
            _ => Err(Stop::Clever(e.line)),
        }
    }

    // Does `v` match? Binds what the pattern names.
    fn fits_pat(&self, p: &Pat, v: &Val, room: &mut Room) -> Result<bool, Stop> {
        if let (Val::Mut(_, _), false) = (v, matches!(p.kind, PatKind::Wild | PatKind::Bind(_, _, _, _) | PatKind::Or(_))) {
            // Of what is behind a `&mut`, the names in the pattern get `&mut`s to the parts.
            let now = room.settled(v.clone(), p.line)?;
            let plain = matches!(p.kind, PatKind::Lit(_) | PatKind::Range(_, _, _) | PatKind::Path(_) | PatKind::Ref(_));
            return self.fits_pat(p, &if plain { now } else { lent(v, now) }, room);
        }
        match &p.kind {
            PatKind::Wild | PatKind::Rest => Ok(true),
            PatKind::Bind(_, _, RefKind::Mut, _) if !matches!(v, Val::Mut(_, _)) => Err(Stop::Clever(p.line)),
            PatKind::Bind(n, _, _, sub) => {
                room.vars.push((n.clone(), v.clone()));
                match sub {
                    Some(s) => self.fits_pat(s, v, room),
                    None => Ok(true),
                }
            }
            PatKind::Ref(x) => self.fits_pat(x, v, room),
            PatKind::Or(all) => {
                for x in all {
                    let mark = room.vars.len();
                    if self.fits_pat(x, v, room)? {
                        return Ok(true);
                    }
                    room.vars.truncate(mark);
                }
                Ok(false)
            }
            PatKind::Lit(e) => match (self.value(e, room)?, v) {
                (Val::Int(a, _), Val::Int(b, _)) => Ok(a == *b),
                (Val::Str(a), Val::Str(b)) => Ok(a == *b),
                _ => Err(Stop::Clever(p.line)),
            },
            PatKind::Range(lo, hi, closed) => {
                let Val::Int(n, _) = v else { return Err(Stop::Clever(p.line)) };
                let low = match lo { Some(e) => self.number(e, room)?.0 <= *n, None => true };
                let high = match hi { Some(e) => self.number(e, room)?.0 + *closed as i128 > *n, None => true };
                Ok(low && high)
            }
            PatKind::Path(path) => {
                let e = Expr { id: p.id, line: p.line, kind: ExprKind::Path(path.clone()) };
                match (self.named(&e, path, room)?, v) {
                    (Val::Int(a, _), Val::Int(b, _)) => Ok(a == *b),
                    (Val::Data(_, a, _), Val::Data(_, b, _)) => Ok(a == *b),
                    _ => Err(Stop::Clever(p.line)),
                }
            }
            PatKind::Tuple(ps) | PatKind::Slice(ps) => match v {
                Val::List(items) => self.fit_all(ps, items, room),
                _ => Err(Stop::Clever(p.line)),
            },
            PatKind::TupleStruct(canon, ps) => match v {
                Val::Data(_, variant, fields) => {
                    if !variant.is_empty() && *variant != canon[canon.len() - 1] {
                        return Ok(false);
                    }
                    let items: Vec<Val> = fields.iter().map(|(_, v)| v.clone()).collect();
                    self.fit_all(ps, &items, room)
                }
                _ => Err(Stop::Clever(p.line)),
            },
            PatKind::Struct(canon, fs) => match v {
                Val::Data(_, variant, fields) => {
                    if !variant.is_empty() && *variant != canon[canon.len() - 1] {
                        return Ok(false);
                    }
                    for f in fs {
                        let v = fields.iter().find(|(n, _)| *n == f.name).map(|(_, v)| v.clone()).ok_or(Stop::Clever(p.line))?;
                        if !self.fits_pat(&f.pat, &v, room)? {
                            return Ok(false);
                        }
                    }
                    Ok(true)
                }
                _ => Err(Stop::Clever(p.line)),
            },
        }
    }

    fn fit_all(&self, ps: &[Pat], items: &[Val], room: &mut Room) -> Result<bool, Stop> {
        let rest = ps.iter().position(|p| matches!(p.kind, PatKind::Rest));
        if rest.is_none() && ps.len() != items.len() {
            return Ok(false);
        }
        for (i, p) in ps.iter().enumerate() {
            let at = match rest {
                Some(r) if i == r => continue,
                Some(r) if i > r => items.len() + i - ps.len(),
                _ => i,
            };
            if at >= items.len() || !self.fits_pat(p, &items[at], room)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

// After one pass of a loop: the value if this ended it, or None to go on.
fn around(out: Out, label: &str) -> Result<Option<Val>, Stop> {
    match out {
        Ok(_) => Ok(None),
        Err(Stop::Break(l, v)) if l.is_empty() || l == label => Ok(Some(v)),
        Err(Stop::Continue(l)) if l.is_empty() || l == label => Ok(None),
        Err(other) => Err(other),
    }
}

// The parts of `now`, each as a `&mut` by way of `whole`.
fn lent(whole: &Val, now: Val) -> Val {
    let Val::Mut(at, steps) = whole else { return now };
    let part = |step: String| Val::Mut(*at, steps.iter().cloned().chain([step]).collect());
    match now {
        Val::List(items) => Val::List((0..items.len()).map(|i| part(i.to_string())).collect()),
        Val::Data(ty, variant, fields) => Val::Data(ty, variant, fields.into_iter().map(|(n, _)| (n.clone(), part(n))).collect()),
        other => other,
    }
}

// Is there a `&mut` in it? That is one only to whoever has the variable.
fn lends(v: &Val) -> bool {
    match v {
        Val::Int(_, _) | Val::Str(_) | Val::Unseen => false,
        Val::List(items) => items.iter().any(lends),
        Val::Data(_, _, fields) => fields.iter().any(|(_, v)| lends(v)),
        Val::Mut(_, _) => true,
    }
}

fn said_by(t: &Ty, v: &Val, generics: &[Generic], env: &mut HashMap<String, Ty>) {
    let of = match (t, v) {
        (Ty::Ref(x) | Ty::RefMut(x), _) => return said_by(x, v, generics, env),
        (Ty::Con(n, args), Val::List(items)) if n == "Array" || n == "tuple" && args.len() == items.len() => {
            for (i, x) in items.iter().enumerate() {
                said_by(&args[if n == "Array" { 0 } else { i }], x, generics, env);
                if n == "Array" {
                    break; // one is like the others
                }
            }
            if n == "Array" {
                if let (Ty::Con(name, _) | Ty::Param(name), false) = (&args[1], generics.is_empty()) {
                    if !env.contains_key(name) && generics.iter().any(|g| g.name == *name) {
                        env.insert(name.clone(), con(&format!("#{}", items.len())));
                    }
                }
            }
            return;
        }
        (_, Val::Data(t, _, _) | Val::Int(_, t)) if !t.is_empty() => con(t),
        _ => return,
    };
    let name = con_name(t);
    if !env.contains_key(&name) && generics.iter().any(|g| g.name == name) {
        env.insert(name, of);
    }
}
