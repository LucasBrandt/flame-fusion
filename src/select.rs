// Which impl? Bodies are checked with concrete types, but rustc looks a method up in what a type
// parameter's bounds promise, whatever the concrete type may have on top. So inside a generic
// function `T` is `Ty::Tag("T", i32)`: an i32 that remembers it was written as T. Everything sees
// through the tag, except the lookups here.
use std::collections::HashMap;

use crate::ast::*;
use crate::infer::*;
use crate::parser::is_binding;

// The traits whose missing type argument is Self.
const SELFISH: [&str; 24] = [
    "Add", "Sub", "Mul", "Div", "Rem", "BitAnd", "BitOr", "BitXor", "Shl", "Shr", "AddAssign", "SubAssign", "MulAssign", "DivAssign",
    "RemAssign", "BitAndAssign", "BitOrAssign", "BitXorAssign", "ShlAssign", "ShrAssign", "PartialEq", "PartialOrd",
    "Sum", "Product",
];

// Which of std's traits has an associated type of this name.
pub fn std_assoc(trait_name: &str, name: &str) -> bool {
    match name {
        "Output" => SELFISH[..10].contains(&trait_name) || ["Neg", "Not", "Index", "SliceIndex", "Future", "Fn", "FnMut", "FnOnce"].contains(&trait_name),
        "Item" => ["Iterator", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator"].contains(&trait_name),
        "IntoIter" => trait_name == "IntoIterator",
        "Err" => trait_name == "FromStr",
        "Error" => trait_name == "TryFrom" || trait_name == "TryInto",
        "Owned" => trait_name == "ToOwned",
        "Target" => trait_name == "Deref" || trait_name == "DerefMut",
        _ => false,
    }
}

// What a bound is about, as a key: T, T::Item, &T.
pub fn param_key(t: &Ty) -> Option<String> {
    match t {
        Ty::Param(n) | Ty::Tag(n, _) => Some(n.clone()),
        Ty::Con(n, args) if n == "gat~" => param_key(&args[0]),
        Ty::Proj(b, name, _) => param_key(b).map(|k| format!("{}::{}", k, name)),
        Ty::Ref(x) => param_key(x).map(|k| format!("&{}", k)),
        Ty::RefMut(x) => param_key(x).map(|k| format!("&mut {}", k)),
        _ => None,
    }
}

// One type parameter's bounds, `where` clauses about its projections included, as (type, bound).
pub fn bounds_in(generics: &Vec<Generic>) -> Vec<(Ty, Ty)> {
    let mut out = Vec::new();
    for g in generics {
        for b in &g.bounds {
            match b {
                Ty::Con(n, a) if n == "where" => out.push((a[0].clone(), a[1].clone())),
                _ => out.push((Ty::Param(g.name.clone()), b.clone())),
            }
        }
    }
    out
}

// How soon a method that takes its `self` like that is found, if the place at hand is a `first`.
pub fn reach(kind: SelfKind, first: SelfKind) -> usize {
    match kind {
        k if k == first => 0,
        SelfKind::Value => 2, // (1: see `std_promise`)
        SelfKind::Shared => 3,
        _ => 4,
    }
}

impl Cx {
    // Writes down what the bounds of the function being checked promise.
    pub fn promise(&mut self, sig: &Sig) {
        let mut list = bounds_in(&sig.bounds);
        if sig.in_trait {
            let args = sig.generics.iter().take(sig.n_impl).map(|g| Ty::Param(g.clone())).collect();
            list.push((Ty::Param("Self".to_string()), Ty::Con(sig.trait_name.clone(), args)));
        }
        self.promise_all(list);
    }

    pub fn promise_all(&mut self, list: Vec<(Ty, Ty)>) {
        self.given = HashMap::new();
        for (of, bound) in list {
            // `where Standard: Distribution<T>` promises something about a type we know.
            let key = param_key(&of).unwrap_or(format!("={}", show(&self.concrete(&of))));
            let bound = self.concrete(&bound);
            if is_con(&bound, "Sized") && key.starts_with('=') {
                continue; // `where Self: Sized` in an impl says nothing new
            }
            self.given.entry(key).or_insert_with(Vec::new).push(bound);
        }
    }

    // The parameter, or projection of one, that `t` was written as.
    pub fn tag_of(&self, t: &Ty) -> Option<String> {
        match t {
            Ty::Con(_, _) => None, // most of them
            Ty::Tag(n, _) => Some(n.clone()),
            Ty::Var(v) => match self.bound_to(*v) {
                Some(next) => self.tag_of(&next),
                None => self.opaque.get(v).cloned(),
            },
            Ty::Ref(x) => self.tag_of(x).map(|n| format!("&{}", n)),
            Ty::RefMut(x) => self.tag_of(x).map(|n| format!("&mut {}", n)),
            _ => None,
        }
    }

    // What the promises about `t` are filed under.
    pub fn known_as(&self, t: &Ty) -> Option<String> {
        let tag = self.tag_of(t);
        if tag.is_some() || self.given.is_empty() {
            return tag;
        }
        let key = format!("={}", show(&self.full(t)));
        if self.given.contains_key(&key) { Some(key) } else { None }
    }

    // The type a tag stands for: `M::Wide` is what M's impl says.
    fn tag_ty(&self, tag: &str) -> Option<Ty> {
        if let Some(at) = tag.rfind("::") {
            let base = self.tag_ty(&tag[..at])?;
            return self.project(&base, &tag[at + 2..], None).map(|t| Ty::Tag(tag.to_string(), Box::new(t)));
        }
        self.env.get(tag).cloned()
    }

    // Everything known about a tag: its own bounds, what its trait says about an associated type,
    // and all their supertraits.
    pub fn promises(&self, tag: &str) -> Vec<Ty> {
        if self.given.is_empty() {
            return Vec::new();
        }
        let mut out = self.given.get(tag).cloned().unwrap_or_default();
        if let Some(at) = tag.rfind("::") {
            let name = &tag[at + 2..];
            for b in self.promises(&tag[..at]) {
                if let Ty::Con(tr, args) = &b {
                    // `type Items: Iterator<Item: Show>`
                    if tr == "about" {
                        let path = con_name(&args[0]);
                        if path == name {
                            out.push(args[1].clone());
                        } else if let Some(rest) = path.strip_prefix(name).and_then(|p| p.strip_prefix("::")) {
                            out.push(Ty::Con("about".to_string(), vec![con(rest), args[1].clone()]));
                        }
                        continue;
                    }
                    // `I: Iterator<Item = S>`: what is known about S.
                    if name == "Item" && args.len() == 1 && std_assoc(tr, name) {
                        if let Some(t) = self.tag_of(&args[0]) {
                            out.extend(self.promises(&t));
                        }
                    }
                    if let Some(def) = self.traits.get(tr) {
                        if let Some(a) = def.assoc.iter().find(|a| a.name == name) {
                            let of = self.tag_ty(&tag[..at]);
                            let env = self.trait_env(def, args, of.as_ref());
                            out.extend(a.bounds.iter().map(|x| self.lower_in(x, &env)));
                        }
                    }
                }
            }
        }
        // `trait Sum: Add<Self::Item>`: finding out what Item is asks for the promises, too.
        let busy = self.promising.replace(true);
        let of = if busy || tag.contains("::") { None } else { self.env.get(tag) };
        let mut i = 0;
        while i < out.len() {
            if let Ty::Con(tr, args) = out[i].clone() {
                if let Some(def) = self.traits.get(&tr) {
                    let env = self.trait_env(def, &args, of);
                    for s in def.supers.iter().chain(&def.about) {
                        let s = self.lower_in(s, &env);
                        if !out.contains(&s) {
                            out.push(s);
                        }
                    }
                }
            }
            i += 1;
        }
        self.promising.set(busy);
        out
    }

    pub fn trait_env(&self, def: &TraitDef, args: &Vec<Ty>, of: Option<&Ty>) -> HashMap<String, Ty> {
        let mut env = HashMap::new();
        env.insert("Self".to_string(), of.cloned().unwrap_or(Ty::Param("Self".to_string())));
        let mut given = args.iter().filter(|a| !is_binding(a));
        for g in &def.generics {
            let t = match (given.next(), &g.default) {
                (Some(t), _) => t.clone(),
                (None, Some(d)) => self.lower_in(d, &env),
                (None, None) => con("_"),
            };
            env.insert(g.name.clone(), t);
        }
        env
    }

    // A trait's arguments with the missing ones filled in, `=Item` bindings left out.
    pub fn trait_args(&self, tr: &str, args: &Vec<Ty>, of: &Ty) -> Vec<Ty> {
        if tr == "Iterator" || tr == "IntoIterator" {
            return Vec::new(); // what stands there is the item
        }
        if let Some(def) = self.traits.get(tr) {
            let env = self.trait_env(def, args, Some(of));
            return def.generics.iter().map(|g| env[&g.name].clone()).collect();
        }
        let given: Vec<Ty> = args.iter().filter(|a| !is_binding(a)).cloned().collect();
        if given.is_empty() && SELFISH.contains(&tr) { vec![of.clone()] } else { given }
    }

    // Does an impl's `Trait<have>` answer a request for `Trait<want>` on `t`?
    pub fn args_fit(&self, tr: &str, have: &Vec<Ty>, want: &Vec<Ty>, t: &Ty, map: &mut HashMap<String, Ty>) -> bool {
        let have = self.trait_args(tr, have, t);
        let want = self.trait_args(tr, want, t);
        have.iter().zip(&want).all(|(h, w)| is_con(w, "_") || is_con(h, "_") || self.matches(h, &self.lower_boxes(w), map))
    }

    fn lower_boxes(&self, t: &Ty) -> Ty {
        untag(t)
    }

    // The method `name` that `t` has through `Trait<args>`: an impl's own, else the default.
    pub fn select(&self, t: &Ty, tr: &str, args: &Vec<Ty>, name: &str) -> Option<usize> {
        let t = self.own(t);
        // What `dyn Tr` does for Tr is up to the object, even if an `impl<T: ?Sized> Tr for T` is there for it too.
        let object = matches!(&t, Ty::Con(n, of) if n.strip_prefix("dyn ") == Some(tr) && of.iter().map(show).eq(args.iter().map(show))) && self.is_user_trait(tr);
        let mut second = None; // `impl Tr for [X]`, asked about a Vec
        for key in keys_of(&t) {
            for id in self.under(&key, name) {
                let s = &self.sigs[id];
                if s.in_trait || s.trait_name != tr || object {
                    continue;
                }
                let mut map = HashMap::new();
                if self.matches(&s.self_ty, &t, &mut map) && self.args_fit(tr, &s.trait_args, args, &t, &mut map) && self.bounds_hold(&s.bounds, &map) {
                    // (`impl Convert<&[T]>` and `impl Convert<&Vec<T>>` for one type, too.)
                    if !other_list(&s.self_ty, &t) && !s.trait_args.iter().zip(args).any(|(h, w)| other_list(h, w)) {
                        return Some(id);
                    }
                    second = second.or(Some(id));
                }
            }
        }
        if second.is_some() && !self.has_exact_impl(&t, tr) {
            return second;
        }
        if is_own(&t) && !(self.own_trait(tr) && self.fits(&t, tr, args)) {
            return self.select(&peel_one(&t), tr, args, name);
        }
        self.under(tr, name).first().copied()
    }

    // The method that the bounds on `tag` give a value of type `t`, and the bound it came from.
    pub fn promised(&self, tag: &str, t: &Ty, name: &str) -> Option<(usize, Ty)> {
        self.promised_to(tag, t, name, SelfKind::Value)
    }

    // The same where two traits have the name, one with `self` and one with `&self`, say: rustc takes the one that needs the least to be done.
    // That is what takes the place as it is (`first`), then `self`, `&self`, `&mut self`.
    pub fn promised_to(&self, tag: &str, t: &Ty, name: &str, first: SelfKind) -> Option<(usize, Ty)> {
        let several = self.trait_methods.get(name).is_some_and(|l| l.len() > 1);
        let far = |i: usize| reach(self.sigs[i].self_kind, first);
        let mut best: Option<(usize, Ty)> = None;
        for b in self.promises(tag) {
            if let Ty::Con(tr, args) = &b {
                let declared = !self.under(tr, name).is_empty();
                // Nobody knows yet what an `impl Trait` is, but it has what the trait declares.
                let open = matches!(self.shallow(t), Ty::Var(_));
                let found = if open { self.under(tr, name).first().copied() } else { self.select(t, tr, args, name) };
                if let Some(id) = found {
                    // R = &mut File: the file is what can read. But `r.bytes()` takes the reference.
                    if self.forwards(t, tr) && self.sigs[id].self_kind != SelfKind::Value {
                        continue;
                    }
                    if declared || self.sigs[id].user {
                        if !several {
                            return Some((id, b.clone()));
                        }
                        if best.as_ref().is_none_or(|(i, _)| far(id) < far(*i)) {
                            best = Some((id, b.clone()));
                        }
                    }
                }
            }
        }
        best
    }

    // `T::Item` where T has several bounds: the trait that has an Item.
    pub fn assoc_trait(&self, tag: &str, name: &str) -> Option<Ty> {
        for b in self.promises(tag) {
            if let (Ty::Fn(_, _), "Output") = (&b, name) {
                return Some(con("FnOnce"));
            }
            if let Ty::Con(tr, _) = &b {
                let has = match self.traits.get(tr) {
                    Some(def) => def.assoc.iter().any(|a| a.name == name),
                    None => std_assoc(tr, name),
                };
                if has {
                    return Some(b);
                }
            }
        }
        None
    }

    // Pins the arguments of a method's trait down to what the bound said.
    pub fn settle_bound(&mut self, c: &Callee, bound: &Ty) {
        if let Ty::Con(tr, args) = bound {
            let sig = self.sigs[c.sig].clone();
            let want = self.trait_args(tr, args, &c.self_ty);
            let have: Vec<Ty> = if sig.in_trait {
                c.args.iter().take(sig.n_impl).cloned().collect()
            } else {
                let map: HashMap<String, Ty> = sig.generics.iter().cloned().zip(c.args.iter().cloned()).collect();
                self.trait_args(tr, &sig.trait_args.iter().map(|a| subst(a, &map)).collect(), &c.self_ty)
            };
            for (h, w) in have.iter().zip(&want) {
                if !is_con(w, "_") && !is_con(h, "_") {
                    self.unify(h, w);
                }
            }
        }
    }
}
