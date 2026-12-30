// Lifetimes, for the few programs that can tell by them which type something is (`types::finer`): `for<'a> fn(&'a u8)` is another
// type than `fn(&'static u8)`. Everywhere else they are gone once a type is read, and what is left of them here is only this:
// which lifetimes in a function type or trait object belong to its own `for<..>`, and which of those are the same one.
//
// The parser writes a lifetime as a tag around the type that has it, `Tag("'a", &u8)`, or `Tag("'a '_", Pair)`; what a trait object
// lasts for is a `'+a`. Without a tag it was left out. Around a function's result it puts `of~<R, unsafe, for 'a>`, and behind the
// arguments of a trait `='<'a|'b>`: names of the `for`, then the trait's own. When the type is lowered, and its aliases are gone,
// `settle` takes the tags off and says instead `of~<R, unsafe, ~0.0:0;r:0>`: the places of all lifetimes that are bound here, each
// with a number that goes by where it is first seen. A place is the way there through the arguments of types, and does not depend on
// how the others are called, or on what a type parameter turned out to be.
use std::collections::HashMap;

use crate::ast::*;
use crate::types::*;
use crate::typename::Homes;

// What the parser has seen of lifetimes, for whoever reads the type around them.
#[derive(Default)]
pub struct Lives {
    pub fine: bool,            // whether any of this is wanted
    pub seen_to: bool,         // `ty_with_lives` has the type that comes next
    pub object: bool,          // next come the bounds of a `dyn`
    pub kept: bool,            // this is inside of a function type, a trait object or an alias
    pub bound: Vec<String>,    // of the last `for<..>`
    pub given: Vec<String>,    // among the arguments of the last path
    pub lasts: String,         // `dyn Shape + 'a`
    pub more: bool,            // the arguments of the last function type end in `...`
    pub declared: Vec<String>, // by the last `<..>` of an item
}

const TAKEN: &str = "'!"; // by a `for` further inside
const FOREIGN: &str = "'="; // around what a type parameter stood for: nothing in there has to do with this type

// A function type as it is read.
pub fn bound_by(t: Ty, quals: &str, bound: &str) -> Ty {
    match t {
        Ty::Fn(args, r) => Ty::Fn(args, Box::new(Ty::Con("of~".to_string(), vec![*r, con(quals), con(&format!("for {}", bound))]))),
        other => other,
    }
}

// `type F<'a, T> = fn(&'a T, T)`: what was left out in the argument of an `F<'_, &u8>` is one lifetime, wherever F uses it, and it
// belongs to the function type that the F is written in, so many of them deep, and not to F's own: `'_2_7`.
pub fn left_out(depth: usize, number: usize) -> String {
    format!("'_{}_{}", depth, number)
}

fn depth_of(life: &str) -> Option<usize> {
    life.strip_prefix("'_")?.split_once('_')?.0.parse().ok()
}

// A trait object of which the parser's own words are gone: see `settle`.
pub fn is_settled_object(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, args) if n.starts_with("dyn ") && !args.iter().any(|a| is_mark(a, "='")))
}

fn is_object(t: &Ty) -> bool {
    match t {
        Ty::Con(n, args) => n.starts_with("dyn ") || n == "dynfn" || is_mere_mark(n, args) && is_object(&args[0]),
        Ty::Tag(n, x) => is_life(n) && !n.starts_with("'+") && n != FOREIGN && is_object(x), // `dyn Tr<'a>`
        _ => false,
    }
}

// A trait object behind a reference lasts as long as that, wherever it is.
fn behind_ref(t: &Ty, homes: &Homes, next: &dyn Fn() -> String) -> Ty {
    match t {
        _ if is_object(t) => with_lives_of_object(t, homes, next),
        Ty::Con(n, args) if passes_on(n, t) => Ty::Con(n.clone(), args.iter().map(|a| behind_ref(a, homes, next)).collect()),
        _ => with_all_lives(t, homes, next),
    }
}

// Does what is around this count for a trait object in it? For what has a syntax of its own it does. (A Vec is written like any
// type, a slice is not.)
fn passes_on(name: &str, t: &Ty) -> bool {
    matches!(name, "*ptr" | "tuple" | "Array") || is_slice(t)
}

fn with_lives_of_object(t: &Ty, homes: &Homes, next: &dyn Fn() -> String) -> Ty {
    match t {
        Ty::Con(n, args) if is_mere_mark(n, args) && n != "dynfn" => {
            let first = with_lives_of_object(&args[0], homes, next);
            Ty::Con(n.clone(), std::iter::once(first).chain(args[1..].iter().cloned()).collect())
        }
        Ty::Tag(n, x) => {
            let named: Vec<String> = n.split(' ').map(|l| if l == "'_" { next() } else { l.to_string() }).collect();
            Ty::Tag(named.join(" "), Box::new(with_parts(x, &|x| with_all_lives(x, homes, next))))
        }
        _ => match count(t, homes) {
            0 => with_parts(t, &|x| with_all_lives(x, homes, next)),
            n => Ty::Tag((0..n).map(|_| next()).collect::<Vec<_>>().join(" "), Box::new(with_parts(t, &|x| with_all_lives(x, homes, next)))),
        },
    }
}

// The same type with names for all that was left out, each made by `next`.
pub fn with_all_lives(t: &Ty, homes: &Homes, next: &dyn Fn() -> String) -> Ty {
    let inside = |x: &Ty| with_parts(x, &|x| with_all_lives(x, homes, next));
    match t {
        Ty::Tag(n, _) if n == FOREIGN => t.clone(),
        // How long a trait object lasts is decided here as well: what is around it in the alias does not matter.
        _ if is_object(t) => Ty::Tag("'+'static".to_string(), Box::new(with_lives_of_object(t, homes, next))),
        Ty::Tag(n, x) if is_life(n) => {
            let named: Vec<String> = n.split(' ').map(|l| if l == "'_" { next() } else if l == "'+'_" { format!("'+{}", next()) } else { l.to_string() }).collect();
            let x = match &**x {
                x if n.starts_with("'+") => with_lives_of_object(x, homes, next),
                Ty::Ref(x) => ref_to(behind_ref(x, homes, next)),
                Ty::RefMut(x) => mut_to(behind_ref(x, homes, next)),
                x => inside(x),
            };
            Ty::Tag(named.join(" "), Box::new(x))
        }
        // Settled already: what was left out there is that function's.
        Ty::Fn(_, _) => inside(t),
        Ty::Ref(x) => Ty::Tag(next(), Box::new(ref_to(behind_ref(x, homes, next)))),
        Ty::RefMut(x) => Ty::Tag(next(), Box::new(mut_to(behind_ref(x, homes, next)))),
        _ => match count(t, homes) {
            0 => inside(t),
            n => Ty::Tag((0..n).map(|_| next()).collect::<Vec<_>>().join(" "), Box::new(inside(t))),
        },
    }
}

pub fn is_life(tag: &str) -> bool {
    tag.starts_with('\'')
}

pub fn foreign(t: Ty) -> Ty {
    Ty::Tag(FOREIGN.to_string(), Box::new(t))
}

pub fn without_lives(t: &Ty) -> Ty {
    match t {
        Ty::Tag(n, x) if is_life(n) => without_lives(x),
        _ => with_parts(t, &without_lives),
    }
}

// The body of `type Name<'a> = ..`, where 'a is this.
pub fn rename(t: &Ty, names: &HashMap<String, String>) -> Ty {
    match t {
        Ty::Tag(n, x) if is_life(n) => {
            let own = n.starts_with("'+");
            let new: Vec<String> = n.split(' ').map(|l| {
                let l = if own { l.replacen("'+", "", 1) } else { l.to_string() };
                let l = names.get(&l).cloned().unwrap_or(l);
                if own { format!("'+{}", l) } else { l }
            }).collect();
            Ty::Tag(new.join(" "), Box::new(rename(x, names)))
        }
        // `for<'b> Tr<'a, 'b>`, as the parser leaves it: those of its own `for` hide others.
        Ty::Con(n, args) if n == "='" => {
            let (bound, given) = name_in(&args[0]).split_once('|').unwrap();
            let own: Vec<&str> = bound.split(' ').collect();
            let new: Vec<String> = given.split(' ').map(|l| names.get(l).filter(|_| !own.contains(&l)).cloned().unwrap_or(l.to_string())).collect();
            con1(n, con(&format!("{}|{}", bound, new.join(" "))))
        }
        _ => with_parts(t, &|x| rename(x, names)),
    }
}

// These are no step on the way to a place.
fn is_mere_mark(name: &str, args: &Vec<Ty>) -> bool {
    matches!(mark_of(name, args), Mark::Code | Mark::Quiet) || name == "also" // (which can have impls of its own, see `finer`)
}

// How many lifetimes a type has besides its other arguments.
fn count(t: &Ty, homes: &Homes) -> usize {
    match t {
        Ty::Ref(_) | Ty::RefMut(_) => 1,
        Ty::Con(n, _) => homes.free_in(n.strip_prefix("dyn ").unwrap_or(n)),
        _ => 0,
    }
}

struct Settling<'a> {
    homes: &'a Homes,
    bound: Vec<String>,
    function: bool,       // and then what is left out is bound here
    nested: bool,         // in a function type further inside
    further: Vec<String>, // the same as `inputs` from there: only an alias can have brought those that count, and then there are no others
    inputs: Vec<String>,  // of the arguments, for a result that says none
    in_result: bool,
    seen: Vec<String>,
    places: Vec<String>,
    fresh: usize,
    open: bool, // there is one of std's iterators in it, of which nobody keeps the lifetimes
    depth: usize, // how many function types and trait objects this is in, itself included
}

impl Settling<'_> {
    // Which lifetime is meant by this one at a place.
    fn meant(&mut self, name: &str) -> String {
        match name {
            "'_" if !self.function || self.nested => name.to_string(),
            _ if name != "'_" && !self.owns(name) => name.to_string(),
            _ if self.in_result => {
                let mut all = if self.inputs.is_empty() { self.further.clone() } else { self.inputs.clone() };
                all.dedup();
                if all.len() == 1 { all.remove(0) } else { "'static".to_string() }
            }
            "'_" => {
                self.fresh += 1;
                format!("'{}", self.fresh)
            }
            _ => name.to_string(),
        }
    }

    // Is this one that was left out somewhere in this function type? See `left_out`.
    fn owns(&self, name: &str) -> bool {
        self.function && depth_of(name).is_some_and(|d| d >= self.depth)
    }

    // => what an outer `for` still has to see of it.
    fn life(&mut self, name: String, place: &str) -> String {
        if name != TAKEN && !self.in_result {
            if self.nested { self.further.push(name.clone()) } else { self.inputs.push(name.clone()) }
        }
        let mine = self.bound.contains(&name) || self.owns(&name) || name[1..].starts_with(|c: char| c.is_ascii_digit());
        if !mine {
            return name;
        }
        let at = self.seen.iter().position(|n| *n == name).unwrap_or_else(|| {
            self.seen.push(name);
            self.seen.len() - 1
        });
        self.places.push(format!("{}:{}", place, at));
        TAKEN.to_string()
    }

    // How long a trait object lasts has a place, too, though it is only there if some `for` binds it.
    // `near`: the lifetime of the reference around this, which is how long a trait object there lasts if it does not say.
    fn walk(&mut self, t: &Ty, place: &str, near: Option<&str>) -> Ty {
        match t {
            Ty::Tag(n, _) if n == FOREIGN => t.clone(),
            Ty::Tag(n, x) if n.starts_with("'+") => self.object(x, place, &n[2..]),
            Ty::Tag(n, x) if is_life(n) => self.with_lives(x, place, n.split(' ').map(|l| l.to_string()).collect(), near),
            Ty::Tag(n, x) => Ty::Tag(n.clone(), Box::new(self.walk(x, place, near))),
            Ty::Con(n, _) if n == "dynfn" && near.is_some() => self.object(t, place, near.unwrap()),
            Ty::Con(n, args) if is_mere_mark(n, args) => {
                let first = self.walk(&args[0], place, near);
                Ty::Con(n.clone(), std::iter::once(first).chain(args[1..].iter().cloned()).collect())
            }
            Ty::Con(n, _) => {
                self.open = self.open || n == "Iter"; // (what a `_` stands for is never bound here)
                if let (Some(near), Ty::Con(_, args), true) = (near, t, passes_on(n, t)) {
                    let inner = args.iter().enumerate().map(|(i, a)| self.walk(a, &format!("{}.{}", place, i), Some(near))).collect();
                    return Ty::Con(n.clone(), inner);
                }
                let left_out = vec!["'_".to_string(); count(t, self.homes)];
                self.with_lives(t, place, left_out, near)
            }
            Ty::Ref(_) | Ty::RefMut(_) => self.with_lives(t, place, vec!["'_".to_string()], None),
            Ty::Fn(_, _) => self.parts(t, place),
            _ => t.clone(),
        }
    }

    fn object(&mut self, t: &Ty, place: &str, lasts: &str) -> Ty {
        let lasts = self.meant(lasts);
        let lasts = self.life(lasts, &format!("{}+", place));
        Ty::Tag(format!("'+{}", lasts), Box::new(self.walk(t, place, None)))
    }

    fn with_lives(&mut self, t: &Ty, place: &str, lives: Vec<String>, near: Option<&str>) -> Ty {
        if let (Ty::Con(n, _), Some(near)) = (t, near) {
            // What the trait says comes first, if that is `'static`.
            let lasting = n.strip_prefix("dyn ").and_then(|tr| self.homes.lasting.get(tr));
            let forever = lasting.is_some_and(|l| l.forever || l.by.iter().any(|i| lives.get(*i).is_some_and(|l| l == "'static")));
            if n.starts_with("dyn ") && !forever {
                let lasts = self.life(near.to_string(), &format!("{}+", place));
                return Ty::Tag(format!("'+{}", lasts), Box::new(self.with_lives(t, place, lives, None)));
            }
        }
        // `Foo` where it is a `Foo<'_>` lets some versions of an alias through that have fewer.
        let lives: Vec<String> = lives.iter().map(|l| self.meant(l)).collect();
        let kept: Vec<String> = lives.iter().enumerate().map(|(i, l)| self.life(l.clone(), &format!("{}'{}", place, i))).collect();
        let near = lives.first().map(|l| l.as_str());
        let inner = match t {
            Ty::Ref(x) => ref_to(self.walk(x, &format!("{}.0", place), near)),
            Ty::RefMut(x) => mut_to(self.walk(x, &format!("{}.0", place), near)),
            _ => self.parts(t, place),
        };
        if kept.is_empty() { inner } else { Ty::Tag(kept.join(" "), Box::new(inner)) }
    }

    fn parts(&mut self, t: &Ty, place: &str) -> Ty {
        match t {
            Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().enumerate().map(|(i, a)| self.walk(a, &format!("{}.{}", place, i), None)).collect()),
            // Of a function inside of this one only what is not its own.
            Ty::Fn(args, r) => {
                let outer = std::mem::replace(&mut self.nested, true);
                let args = args.iter().enumerate().map(|(i, a)| self.walk(a, &format!("{}.{}", place, i), None)).collect();
                let r = self.walk(r, &format!("{}.r", place), None);
                self.nested = outer;
                Ty::Fn(args, Box::new(r))
            }
            _ => t.clone(),
        }
    }
}

// All lifetimes of a function type or trait object that has just been lowered: those that its own `for` binds become a part of the
// type, and the others stay for whatever it is in.
pub fn settle(t: &Ty, homes: &Homes, depth: usize) -> Ty {
    let mut s = Settling { homes, bound: Vec::new(), function: false, nested: false, inputs: Vec::new(), further: Vec::new(), in_result: false, seen: Vec::new(), places: Vec::new(), fresh: 0, open: false, depth };
    match t {
        Ty::Fn(args, r) => {
            let Ty::Con(n, how) = &**r else { return t.clone() };
            let Some(bound) = how.get(2).filter(|_| n == "of~").and_then(|b| name_in(b).strip_prefix("for ")) else { return t.clone() };
            s.bound = bound.split(' ').map(|l| l.to_string()).collect();
            s.function = true;
            let args = args.iter().enumerate().map(|(i, a)| s.walk(a, &i.to_string(), None)).collect();
            s.in_result = true;
            let r = s.walk(&how[0], "r", None);
            let said = if s.open { "?".to_string() } else { format!("~{}", s.places.join(";")) };
            Ty::Fn(args, Box::new(Ty::Con("of~".to_string(), vec![r, how[1].clone(), con(&said)])))
        }
        Ty::Con(n, args) if n.starts_with("dyn ") => {
            let said = args.iter().find_map(|a| match a {
                Ty::Con(n, x) if n == "='" => Some(name_in(&x[0]).to_string()),
                _ => None,
            }).unwrap_or("|".to_string());
            let (bound, given) = said.split_once('|').unwrap();
            s.bound = bound.split(' ').map(|l| l.to_string()).collect();
            let args: Vec<Ty> = args.iter().filter(|a| !is_mark(a, "='")).cloned().collect();
            let mut lives: Vec<String> = given.split(' ').filter(|l| !l.is_empty()).map(|l| l.to_string()).collect();
            let plain = Ty::Con(n.clone(), args);
            lives.resize(count(&plain, homes), "'_".to_string());
            let settled = s.with_lives(&plain, "", lives, None);
            if s.places.is_empty() {
                return settled;
            }
            let more = con1("=~", con(&s.places.join(";")));
            let add = |t: Ty| match t {
                Ty::Con(n, mut args) => {
                    args.push(more.clone());
                    Ty::Con(n, args)
                }
                other => other,
            };
            match settled {
                Ty::Tag(n, x) => Ty::Tag(n, Box::new(add(*x))),
                other => add(other),
            }
        }
        _ => t.clone(),
    }
}

// The other way round, for whoever writes a type down: `Tag("'_", &u8)` where a lifetime is one that this function type or trait object
// binds, and a `'+` around a trait object that says how long it lasts.
pub fn marked(t: &Ty, place: &str, places: &[&str]) -> Ty {
    let next = |x: &Ty, i: usize| marked(x, &format!("{}.{}", place, i), places);
    let is_bound = |end: &str| {
        let at = format!("{}{}", place, end);
        places.iter().any(|p| p.split_once(':').is_some_and(|(p, _)| p == at))
    };
    let with = |name: &str, t: Ty| Ty::Tag(name.to_string(), Box::new(t));
    match t {
        Ty::Ref(x) => if is_bound("'0") { with("'_", ref_to(next(x, 0))) } else { ref_to(next(x, 0)) },
        Ty::RefMut(x) => if is_bound("'0") { with("'_", mut_to(next(x, 0))) } else { mut_to(next(x, 0)) },
        Ty::Tag(n, x) => with(n, marked(x, place, places)),
        Ty::Con(n, args) if is_mere_mark(n, args) => {
            let first = marked(&args[0], place, places);
            let inside = |t: Ty| Ty::Con(n.clone(), std::iter::once(t).chain(args[1..].iter().cloned()).collect());
            // `(dyn A + Send + '_)`
            match first {
                Ty::Tag(l, x) if l == "'+" && n == "also" => with("'+", inside(*x)),
                first if n == "dynfn" && is_bound("+") => with("'+", inside(first)),
                first => inside(first),
            }
        }
        Ty::Con(n, args) => {
            let inner = Ty::Con(n.clone(), args.iter().enumerate().map(|(i, a)| next(a, i)).collect());
            if n.starts_with("dyn ") && is_bound("+") { with("'+", inner) } else { inner }
        }
        Ty::Fn(args, r) => {
            let r = marked(r, &format!("{}.r", place), places);
            Ty::Fn(args.iter().enumerate().map(|(i, a)| next(a, i)).collect(), Box::new(r))
        }
        _ => t.clone(),
    }
}
