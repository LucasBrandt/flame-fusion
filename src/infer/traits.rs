// Which types implement what, and what the associated types of theirs are.
use super::*;
use crate::parser::AUTO;
use crate::facts::{FORMATS, OPERATORS};

impl Cx {
    // Does `t` fit the pattern `p`, whose type parameters may stand for anything?
    pub fn matches(&self, p: &Ty, t: &Ty, map: &mut HashMap<String, Ty>) -> bool {
        if !self.unsized_tags.is_empty() {
            if let (Ty::Param(n), Ty::Tag(tag, _)) = (p, self.stem(t)) {
                if self.unsized_tags.contains(tag) {
                    map.insert(format!("?{}", n), unit()); // for `bounds_hold`
                }
            }
        }
        let sealed = self.sealed.get() && matches!(self.stem(t), Ty::Tag(n, _) if self.is_sealed_tag(n));
        if sealed && match p {
            Ty::Con(n, _) => n != "_",
            Ty::Ref(_) | Ty::RefMut(_) | Ty::Fn(_, _) => true,
            _ => false,
        } {
            return false;
        }
        let exact = if sealed { self.stem(t) } else { self.root(t) };
        if self.fine && !self.lenient.get() {
            if let (Ty::Con(n, x), Ty::Con(m, y)) = (p, exact) {
                // `dyn Error` with and without a Send, function types with other lifetimes.
                if n == m && x.len() > 1 && ["also", "of~", "dynfn"].contains(&n.as_str()) && x[1..] != y[1..] {
                    return false;
                }
                let bound = |args: &Vec<Ty>| args.last().filter(|a| is_mark(a, "=~")).cloned();
                if n == m && n.starts_with("dyn ") && bound(x) != bound(y) {
                    return false;
                }
            }
        }
        let renamed;
        let mut t = self.bare(t);
        if is_own(t) {
            renamed = self.shallow(t);
            t = &renamed;
        }
        if is_own(p) {
            // Only a Box is a Box; but where inference has lost sight of one, it says so.
            return match (p, exact) {
                (Ty::Con(n, x), Ty::Con(m, y)) if is_own(exact) && (n == m || key_of(p) == key_of(exact)) => self.matches(&x[0], &y[0], map),
                (_, Ty::Var(v)) => self.kinds[*v] == 'a',
                _ => self.lenient.get() && self.matches(&peel_one(p), t, map),
            };
        }
        if is_own(exact) && !self.lenient.get() && !is_con(p, "_") && matches!(p, Ty::Con(_, _) | Ty::Ref(_) | Ty::RefMut(_)) {
            return false;
        }
        if let Some(p) = unmark(p) {
            return self.matches(&p, t, map);
        }
        // Mostly it is another type.
        if let Ty::Con(n, _) = p {
            if n != "_" && matches!(t, Ty::Con(m, _) if m != n && m != "_") {
                return false;
            }
        }
        match (p, t) {
            (Ty::Param(n), _) => {
                if let Some(old) = map.get(n) {
                    let old = old.clone();
                    if let (Ty::Var(v), false) = (self.shallow(&old), matches!(t, Ty::Var(_))) {
                        if self.kinds[v] == 'a' {
                            map.insert(n.clone(), exact.clone());
                            return true;
                        }
                    }
                    return old == *exact || (old != *p && self.matches(&old, exact, map));
                }
                map.insert(n.clone(), exact.clone());
                true
            }
            (Ty::Con(n, _), Ty::Var(v)) if n != "_" => match self.kinds[*v] {
                'i' => is_int(n) || n == "Int",
                'f' => is_float(n),
                _ => true,
            },
            (Ty::Tag(_, p), _) => self.matches(p, t, map),
            (Ty::Ref(_) | Ty::RefMut(_) | Ty::Fn(_, _), Ty::Var(v)) if self.kinds[*v] != 'a' => false,
            // A `T` that is some float already, though not yet which, is no `V2<f64>`.
            (Ty::Var(_), Ty::Con(_, _) | Ty::Ref(_) | Ty::RefMut(_) | Ty::Fn(_, _)) if !is_con(t, "_") => match self.root(p) {
                Ty::Var(v) => self.kinds[*v] == 'a' || matches!(t, Ty::Con(m, _) if if self.kinds[*v] == 'f' { is_float(m) } else { is_int(m) || m == "Int" }),
                known => self.matches(known, t, map),
            },
            (_, Ty::Var(_)) | (Ty::Var(_), _) | (Ty::Proj(_, _, _), _) => true,
            (Ty::Con(m, _), _) | (_, Ty::Con(m, _)) if m == "_" => true,
            (Ty::Con(n, xs), Ty::Con(m, ys)) => {
                if n != m || n == "tuple" && xs.len() != ys.len() {
                    return false;
                }
                if self.iter_kinds && n == "Iter" {
                    return self.matches(&xs[0], &ys[0], map) && (xs.len() < 3 || ys.len() < 3 || xs[2] == ys[2] || [&xs[2], &ys[2]].iter().any(|k| con_name(k).starts_with("impl#")));
                }
                for (x, y) in xs.iter().zip(ys) {
                    if !self.matches(x, y, map) {
                        return false;
                    }
                }
                true
            }
            // Writing to a `&mut Vec<u8>` makes it longer, writing to a `&mut [u8]` does not.
            (Ty::RefMut(a), Ty::RefMut(b)) if is_con(a, "Vec") && is_con(&self.shallow(b), "Vec") && is_slice(a) != is_slice(&self.shallow(b)) => false,
            (Ty::Ref(a), Ty::Ref(b)) | (Ty::RefMut(a), Ty::RefMut(b)) => self.matches(a, b, map),
            (Ty::Fn(xs, r), Ty::Fn(ys, s)) => {
                // `F: Fn(A) -> R`: that R is what a function gives, and not what else is said of it.
                let same = xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| self.matches(x, y, map));
                same && if self.fine && !is_mark(r, "of~") { self.matches(r, &result_of(s), map) } else { self.matches(r, s, map) }
            }
            _ => false,
        }
    }

    // (A type parameter that could be such a thing is one: see `unsized_tags`.)
    // Behind a reference this is a `str`, a `[T]` or a `dyn Shape`, for which there is no `impl<T> Show for &T`.
    pub(super) fn has_no_size(&self, t: &Ty) -> bool {
        match self.root(t) {
            Ty::Con(n, args) if mark_of(n, args) == Mark::Quiet => self.has_no_size(&args[0]),
            t => is_slice(t) || matches!(t, Ty::Con(n, _) if n == "str" || n.starts_with("dyn ")),
        }
    }

    // Not with a `where String: Missing`.
    pub fn can_be_called(&self, id: usize) -> bool {
        let wheres = &self.defs[id].wheres;
        if wheres.is_empty() {
            return true;
        }
        let bounds = wheres.iter().map(|b| self.exact(b)).collect();
        self.bounds_hold(&vec![Generic { name: String::new(), bounds, const_ty: None, default: None, maybe_unsized: true, called: String::new() }], &HashMap::new())
    }

    pub fn bounds_hold(&self, bounds: &Vec<Generic>, map: &HashMap<String, Ty>) -> bool {
        let open = |g: &Generic| !self.unsized_tags.is_empty() && map.contains_key(&format!("?{}", g.name));
        if bounds.iter().any(|g| !g.maybe_unsized && (open(g) || map.get(&g.name).is_some_and(|t| self.has_no_size(t)))) {
            return false;
        }
        let none = Vec::new();
        for (of, b) in bounds_in(bounds) {
            let t = match &of {
                Ty::Param(n) => match map.get(n) {
                    Some(t) => t.clone(),
                    None => continue,
                },
                other => self.renormalize(&subst(other, map)),
            };
            let ok = match (&t, &b) {
                (Ty::Proj(_, _, _), _) => true,
                (_, Ty::Con(n, args)) => {
                    // What is still to be found out, like a method's own parameters, can be anything.
                    let args: Vec<Ty> = args.iter().map(|a| {
                        let a = subst(a, map);
                        blank_params(&if has_proj(&a) { self.renormalize(&a) } else { a }) // `R: Convert<I::Item>`
                    }).collect();
                    // `I: Iterator<Item = X>` comes as `Iterator<X>`.
                    let items = ["Iterator", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator"].contains(&n.as_str());
                    // Of `Sub<Days>` and `Sub<Date>`, each with an Output.
                    let plain = Ty::Con(n.clone(), args.iter().filter(|a| !is_binding(a)).cloned().collect());
                    let bound = args.iter().all(|a| {
                        let (have, want) = match a {
                            Ty::Con(name, want) if name.starts_with('=') => (self.project(&t, &name[1..], Some(&plain)), &want[0]),
                            other if items => (self.item_of(&t), other),
                            // `F: Future<Output = X>` comes as `Future<X>`.
                            other if n == "Future" => (self.project(&t, "Output", Some(&con("Future"))), other),
                            _ => return true,
                        };
                        match have {
                            Some(Ty::Proj(_, _, _)) | None => true,
                            Some(h) => is_con(want, "_") || self.matches(want, &h, &mut HashMap::new()),
                        }
                    });
                    let itself = args.is_empty() || OPERATORS.contains(&n.as_str()) && args.iter().all(is_binding);
                    let fits = if itself { self.has_with_itself(&t, n) } else { self.fits(&t, n, if n == "Future" { &none } else { &args }) };
                    // (A Box leads to what is in it, whether that leads anywhere or not.)
                    let leads = (n == "Deref" || n == "DerefMut") && (is_mark(&self.raw(&t), "Box") || is_held(&self.raw(&t)));
                    bound && (fits || leads || self.forwards(&t, n))
                }
                // A `&mut F` can be called like the F.
                (_, Ty::Fn(ps, _)) => match self.unreferenced(&t) {
                    Ty::Fn(have, _) => have.len() == ps.len(),
                    Ty::Param(_) | Ty::Var(_) => true, // rustc has seen to it
                    _ => false,
                },
                _ => true,
            };
            if !ok {
                return false;
            }
        }
        true
    }

    // `impl<F: Fn(A) -> R, R> Tr for F`: only the bound says what R is. And with `A: Less<B, Out = X>, X: If<C, Out = Y>`
    // one says what the next is about, so those that ask about something unknown wait.
    pub fn settle_map(&self, bounds: &Vec<Generic>, map: &mut HashMap<String, Ty>) {
        let mut left = bounds_in(bounds);
        loop {
            let before = left.len();
            let mut wait = Vec::new();
            for (of, b) in left {
                if self.is_about_unknown(&of, &b, map) { wait.push((of, b)) } else { self.settle_by(&of, &b, map) }
            }
            left = wait;
            if left.is_empty() || left.len() == before {
                break;
            }
        }
        for (of, b) in left {
            self.settle_by(&of, &b, map);
        }
    }

    fn is_about_unknown(&self, of: &Ty, b: &Ty, map: &HashMap<String, Ty>) -> bool {
        let open = |t: &Ty| has_inside(t, &|x| matches!(x, Ty::Param(n) if !map.contains_key(n)));
        open(of) || matches!(b, Ty::Con(_, args) if args.iter().any(|a| !is_binding(a) && open(a)))
    }

    fn settle_by(&self, of: &Ty, b: &Ty, map: &mut HashMap<String, Ty>) {
        let t = match of {
            Ty::Param(n) => match map.get(n) {
                Some(t) => t.clone(),
                None => return,
            },
            // `Rows: Sub<Index, Out = X>`, about a type that depends on others or on none at all.
            other if matches!(b, Ty::Con(_, args) if args.iter().any(is_binding)) => {
                let t = self.renormalize(&subst(other, map));
                if has_inside(&t, &|x| matches!(x, Ty::Param(_) | Ty::Proj(_, _, _))) {
                    return;
                }
                t
            }
            _ => return,
        };
        let t = if let Ty::Fn(_, _) = b { self.unreferenced(&t) } else { self.shallow(&t) };
        match (b, t) {
            (Ty::Fn(ps, r), Ty::Fn(have, out)) => {
                for (p, h) in ps.iter().zip(&have) {
                    self.matches(p, h, map);
                }
                self.matches(r, &if self.fine { result_of(&out) } else { *out }, map);
            }
            (Ty::Con(tr, args), t) => {
                let plain = Ty::Con(tr.clone(), args.iter().filter(|a| !is_binding(a)).map(|a| blank_params(&subst(a, map))).collect());
                for a in args {
                    if let Ty::Con(name, want) = a {
                        if name.starts_with('=') {
                            if let Some(have) = self.project(&t, &name[1..], Some(&plain)) {
                                self.matches(&want[0], &have, map);
                            }
                        }
                    }
                    if let (true, Some(item)) = (tr == "Iterator" || tr == "IntoIterator", self.item_of(&t)) {
                        self.matches(a, &item, map);
                    }
                    if let (true, Some(out)) = (tr == "Future" && !is_binding(a), if tr == "Future" { self.project(&t, "Output", Some(&con("Future"))) } else { None }) {
                        self.matches(a, &out, map); // `F: Future<Output = Result<T, E>>`
                    }
                }
            }
            _ => {}
        }
    }

    pub fn implements(&self, t: &Ty, trait_name: &str) -> bool {
        self.fits(t, trait_name, &Vec::new())
    }

    // A `6` has no trait of the program's that is there for `&u64` only, whatever number it is.
    fn number_could(&self, t: &Ty, trait_name: &str) -> bool {
        let Ty::Var(v) = self.bare(t) else { return true };
        let is_it: fn(&str) -> bool = match self.kinds[*v] {
            'i' => is_int,
            'f' => is_float,
            _ => return true,
        };
        if self.kinds[*v] == 'f' && OPERATORS.contains(&trait_name) && !self.impls.contains_key(trait_name) {
            return self.fact(&con("f64"), trait_name, &Vec::new()) != Some(false);
        }
        if trait_name == "Error" {
            return false; // nor is any number an error
        }
        let boxed = is_own(&self.raw(t));
        !self.own_trait(trait_name) || self.impls.get(trait_name).is_some_and(|l| l.iter().any(|i| boxed && self.matches(&i.self_ty, t, &mut HashMap::new()) || !matches!(&i.self_ty, Ty::Con(n, _) if !is_it(n)) && !matches!(i.self_ty, Ty::Ref(_) | Ty::RefMut(_))))
    }

    // Nor is there a `6 == 'a'`, whatever number it is, unless the program says so.
    fn number_compares(&self, t: &Ty, trait_name: &str, args: &Vec<Ty>) -> bool {
        let to = match (trait_name, &args[..]) {
            ("PartialEq" | "PartialOrd", [to]) if matches!(self.shallow(t), Ty::Var(v) if self.kinds[v] != 'a') => to,
            _ => return true,
        };
        let to = self.resolved(to);
        has_blank(&to) || self.matches(&to, t, &mut HashMap::new()) || self.impls.get(trait_name).is_some_and(|l| l.iter().any(|i| {
            let mut map = HashMap::new();
            self.matches(&i.self_ty, t, &mut map) && self.args_fit(trait_name, &i.args, args, t, &mut map) && self.bounds_hold(&i.bounds, &map)
        }))
    }

    // `bounds_hold` for a method or an impl, where nothing may be made up if another one's turn is next.
    pub(super) fn is_chosen(&self, trait_name: &str, method: &str, bounds: &Vec<Generic>, map: &HashMap<String, Ty>) -> bool {
        // (Nearly all methods have no bounds, and nearly all programs none that decide.)
        if bounds.is_empty() {
            return true;
        }
        if self.choosing.is_empty() {
            return self.bounds_hold(bounds, map);
        }
        let what = if method.is_empty() { trait_name.to_string() } else { format!("{}.{}", trait_name, method) };
        let before = self.deciding.replace(self.deciding.get() || self.choosing.contains(&what));
        let holds = self.bounds_hold(bounds, map);
        self.deciding.set(before);
        holds
    }

    // While `sealed`: may only what was promised count for what has this tag? (What a `T::Out` is may be known, except where a `P<T::Out>` is asked: see `Cx::seal`.)
    fn is_sealed_tag(&self, tag: &str) -> bool {
        !tag.contains("::") || self.holding.get() && (!tag.contains('~') || tag.starts_with("impl~"))
    }

    // Does `t` implement `trait_name<args>`? No arguments: with any.
    pub fn fits(&self, t: &Ty, trait_name: &str, args: &Vec<Ty>) -> bool {
        // Cheap answers first: this is asked all the time. A parameter only shows up here while
        // signatures are read, and rustc has made sure that its bounds are enough.
        if let Ty::Var(_) | Ty::Param(_) = self.shallow(t) {
            let boxed = OPERATORS.contains(&trait_name) && is_own(&self.raw(t));
            return if boxed { self.fits_inner(t, trait_name, args) } else { self.number_could(t, trait_name) && self.number_compares(t, trait_name, args) };
        }
        let auto = AUTO.contains(&trait_name);
        if !auto && !self.impls.contains_key(trait_name) {
            return self.fits_inner(t, trait_name, args);
        }
        if let (true, Ty::Tag(n, _)) = (self.sealed.get(), self.stem(t)) {
            if self.is_sealed_tag(n) {
                return self.is_promised(n, t, trait_name);
            }
        }
        let vague = self.sealed.get() || !self.unsized_tags.is_empty() && self.has_unsized_tag(t);
        let t = if vague { t.clone() } else { self.resolved(t) };
        let open = vague || has_var(&t) || args.iter().any(|a| has_var(a));
        let key = format!("{}: {}<{}>", show(&t), trait_name, args.iter().map(|a| show(a)).collect::<Vec<_>>().join(", "));
        if !open && !self.deciding.get() {
            if let Some(known) = self.proved.borrow().get(&key) {
                return *known;
            }
        }
        // What is still open is the same question until something becomes known.
        let so_far = if open { format!("{:?}{} {}<{:?}>", t, if self.holding.get() { ";" } else { ":" }, trait_name, args) } else { String::new() };
        if let (true, Some(known)) = (open, self.proved_so_far.borrow().get(&so_far)) {
            return *known;
        }
        // Something that would follow from itself does not.
        // (But a list that is Send if the rest of it is, is.)
        if self.proving.borrow().contains(&key) {
            return auto;
        }
        if self.proving.borrow().len() > 2000 {
            // rustc gives up after 128, unless told otherwise with `#![recursion_limit]`; any answer here is a guess.
            die(0, &format!("no end to asking whether `{}` has `{}`", show(&t).chars().take(100).collect::<String>(), trait_name));
        }
        self.proving.borrow_mut().push(key.clone());
        let found = self.fits_inner(&t, trait_name, args);
        self.proving.borrow_mut().pop();
        // (A no may be due to a question that is still open further up, or such a yes. Any other is a yes.)
        let sure = found && !auto || self.proving.borrow().is_empty();
        if !open && sure {
            self.proved.borrow_mut().insert(key, found);
        } else if open && sure {
            self.proved_so_far.borrow_mut().insert(so_far, found);
        }
        found
    }

    // `T: Shape`, by a bound, by what a bound brings with it, or by an `impl<T: Named> Shape for T`.
    pub(super) fn is_promised(&self, tag: &str, t: &Ty, trait_name: &str) -> bool {
        let brings = |b: &str| match b {
            "Copy" => trait_name == "Clone",
            "Ord" => ["Eq", "PartialEq", "PartialOrd"].contains(&trait_name),
            "Eq" | "PartialOrd" => trait_name == "PartialEq",
            "Error" => ["Debug", "Display"].contains(&trait_name),
            "DerefMut" => trait_name == "Deref",
            _ => false,
        };
        let promised = self.promises(tag).iter().any(|b| match b {
            Ty::Con(n, _) => self.trait_reaches(n, trait_name) || brings(n),
            Ty::Fn(_, _) => trait_name.starts_with("Fn"),
            _ => false,
        });
        promised || self.impls.get(trait_name).is_some_and(|l| l.iter().any(|i| {
            let mut map = HashMap::new();
            let key = format!("{}: {}", tag, trait_name);
            if !matches!(i.self_ty, Ty::Param(_)) || self.proving.borrow().contains(&key) {
                return false;
            }
            self.proving.borrow_mut().push(key);
            let holds = self.matches(&i.self_ty, t, &mut map) && self.bounds_hold(&i.bounds, &map);
            self.proving.borrow_mut().pop();
            holds
        }))
    }

    // Is there a type parameter behind a reference in it, or in some type, that need not be Sized?
    fn has_unsized_tag(&self, t: &Ty) -> bool {
        match self.stem(t) {
            Ty::Tag(n, _) => self.unsized_tags.contains(n),
            Ty::Ref(x) | Ty::RefMut(x) => self.has_unsized_tag(x),
            Ty::Con(_, args) => args.iter().any(|x| self.has_unsized_tag(x)),
            _ => false,
        }
    }

    // `t` with everything known so far filled in, tags left out.
    pub fn resolved(&self, t: &Ty) -> Ty {
        match self.root(t) {
            Ty::Con(n, args) if n == "given" => self.resolved(&args[0]),
            open @ Ty::Proj(_, _, _) => open.clone(),
            t => with_parts(t, &|x| self.resolved(x)),
        }
    }

    pub(super) fn fits_inner(&self, t: &Ty, trait_name: &str, args: &Vec<Ty>) -> bool {
        let own = self.root(t);
        // (Only two that are known or cannot become the same any more.)
        let sure = |to: &Ty| {
            let (to, t) = (self.resolved(to), self.resolved(t));
            !has_var(&to) && !has_var(&t) || is_slice(&to) != is_slice(&t) || !self.matches(&to, &t, &mut HashMap::new())
        };
        if let (true, Ty::Con(n, args)) = (AUTO.contains(&trait_name), own) {
            if n == "Pin" {
                return self.fits(&args[0], trait_name, &Vec::new()); // whether types are told apart or not
            } else if n == "also" || is_dyn(own) {
                return self.is_marked(own, trait_name);
            }
        }
        let to = match (trait_name, &args[..]) {
            ("PartialEq" | "PartialOrd", [to]) if !has_blank(to) && sure(to) => Some(to),
            _ => None,
        };
        if let (Some(x), Some(to)) = (to.and(self.pinned(own)), to.and_then(|to| self.pinned(to))) {
            return self.fits(&x, trait_name, &vec![to]);
        }
        if trait_name == "Clone" && (is_mark(own, "Box") || is_mark(own, "Pin")) && self.clones_as_box(&peel_one(own)) {
            return true;
        }
        if is_own(&own) {
            for i in self.impls.get(trait_name).unwrap_or(&Vec::new()) {
                let mut map = HashMap::new();
                let about = is_own(&i.self_ty) || matches!(i.self_ty, Ty::Param(_));
                if about && self.matches(&i.self_ty, &own, &mut map) && (args.is_empty() || self.args_fit(trait_name, &i.args, args, &own, &mut map)) && self.bounds_hold(&i.bounds, &map) {
                    return true;
                }
            }
            if let ("Into" | "From", [to]) = (trait_name, &args[..]) {
                if self.matches(to, &own, &mut HashMap::new()) && !other_list(&peel_one(self.root(to)), &peel_one(&own)) {
                    return true; // a `Box<dyn Error>` is `Into<Box<dyn Error>>`
                }
            }
            if let ([to], None) = (&args[..], to) {
                if let Some(known) = self.between(&own, trait_name, to) {
                    return known;
                }
            }
            if let (Some(to), Ty::Con(n, _)) = (to.filter(|_| !is_dyn(&own)), &own) {
                let to = self.root(to);
                // (A `Pin<Box<T>>` can be compared with a `Pin<&U>`, a `Box<T>` only with another one.)
                let could = matches!(to, Ty::Con(m, _) if m == n) && (n == "Pin" || self.matches(to, &own, &mut HashMap::new()));
                return could && self.fits(&peel_one(&own), trait_name, &vec![peel_one(to)]);
            }
            if args.is_empty() && !self.own_trait(trait_name) {
                if let Some(known) = self.having(&own, trait_name) {
                    return known;
                }
            }
            if trait_name == "FromStr" || trait_name.ends_with("ToSocketAddrs") || FORMATS.contains(&trait_name) {
                return false;
            }
            // Of the program's own traits, and of the operators, a Box has only what it was given, and a `dyn A + Send` what every `dyn A` has.
            let object = is_mark(&own, "also") && is_dyn(&own) && self.trait_reaches(&name_in(&own)[4..], trait_name);
            return (object || !self.own_trait(trait_name) && !OPERATORS.contains(&trait_name)) && self.fits(&peel_one(&own), trait_name, args);
        }
        let t = self.shallow(t);
        if let Ty::Var(_) = t {
            return true;
        }
        if let Some(list) = self.impls.get(trait_name) {
            let name = name_in(&t);
            let list_of = has_inside(&t, &|x| is_con(x, "Vec")) && self.traits.contains_key(trait_name);
            for i in list.iter().filter(|i| i.could_be(name)) {
                // `impl Put for Vec<u8>` is not for slices, nor one for `[u8]` for Vecs.
                if list_of && i.user && other_list(&i.self_ty, &t) {
                    continue;
                }
                let mut map = HashMap::new();
                if self.matches(&i.self_ty, &t, &mut map) && (args.is_empty() || self.args_fit(trait_name, &i.args, args, &t, &mut map)) && self.is_chosen(trait_name, "", &i.bounds, &map) {
                    return true;
                }
            }
        }
        if let ([to], None) = (&args[..], to) {
            if let Some(known) = self.between(&own, trait_name, to) {
                return known;
            }
        }
        // What has a PartialEq with itself is as if nobody had said with what.
        let itself = Vec::new();
        let args = match to.map(|to| self.compared(&t, to, trait_name)) {
            Some(Some(known)) => return known,
            Some(None) => &itself,
            None => args,
        };
        let name = con_name(&t);
        if is_float(&name) && ["Eq", "Ord", "Hash"].contains(&trait_name) {
            return false;
        }
        let by_ref = match &t {
            Ty::Ref(_) | Ty::RefMut(_) => true,
            _ => false,
        };
        if name.starts_with("dyn ") && !by_ref {
            // (Which of these one is, only a finer look at its type says.)
            let shown = name.ends_with("Error") && ["Debug", "Display", "ToString"].contains(&trait_name);
            return shown || trait_name == "Any" || self.trait_reaches(&name[4..], trait_name);
        }
        if self.traits.contains_key(trait_name) && trait_name != "Error" {
            return false;
        }
        if let Some(known) = self.fact(&t, trait_name, args) {
            return known;
        }
        if let (true, Some(known)) = (args.is_empty(), self.having(&own, trait_name)) {
            return known;
        }
        // Std's own types: what they are made of decides.
        let structural = ["Debug", "PartialEq", "Eq", "Hash", "PartialOrd", "Ord", "Clone"].contains(&trait_name);
        if let (Ty::Con(_, args), true) = (&t, structural && !self.is_user(&name)) {
            let shared = trait_name == "Clone" && ["Rc", "Weak", "Sender", "PhantomData"].contains(&name.as_str());
            return shared || args.iter().all(|a| con_name(a).starts_with('#') || self.has_with_itself(a, trait_name));
        }
        match trait_name {
            "ExactSizeIterator" | "DoubleEndedIterator" if name == "Iter" || is_range(&t) && trait_name == "ExactSizeIterator" => self.fits(&t, "Iterator", &Vec::new()) && self.std_has(&t, trait_name),
            "DoubleEndedIterator" | "ExactSizeIterator" | "FusedIterator" => self.fits(&t, "Iterator", &Vec::new()),
            "Iterator" | "Future" if by_ref => match &t {
                Ty::RefMut(x) => self.fits(x, trait_name, &Vec::new()),
                _ => false,
            },
            "Future" => name == "Future",
            "Iterator" => ["Iter", "Range", "RangeInclusive", "RangeFrom"].contains(&name.as_str()),
            // A function is Copy, and a closure can be: nobody wrote down which this is.
            "Copy" => self.is_copy(&settled(&self.resolved(&t))) || matches!(t, Ty::Fn(_, _)),
            "Display" => !self.is_user(&name) && !["Vec", "Array", "HashMap", "Option", "Result", "tuple", "()"].contains(&name.as_str()),
            "Debug" | "PartialEq" | "Eq" | "Hash" | "PartialOrd" | "Ord" | "Default" | "Clone" if self.is_user(&name) => {
                // (`derive` asks the same of every type parameter.)
                self.derives(&name, trait_name) && matches!(&t, Ty::Con(_, of) if of.iter().all(|a| con_name(a).starts_with('#') || self.has_with_itself(a, trait_name)))
            }
            "Error" => name.contains("Error") && !self.is_user(&name),
            "Deref" | "DerefMut" if !by_ref && (["()", "tuple", "bool", "char", "str", "Option", "Result", "Array"].contains(&name.as_str()) || is_slice(&t) || is_int(&name) || is_float(&name)) => false,
            // An iterator, a range or a collection other than a Vec leads nowhere.
            "Deref" | "DerefMut" if !by_ref && ["Iter", "Range", "RangeInclusive", "RangeFrom", "HashMap", "HashSet", "BTreeMap", "BTreeSet", "VecDeque", "LinkedList", "BinaryHeap", "Cell", "RefCell", "Mutex", "RwLock", "Future", "Duration", "Instant"].contains(&name.as_str()) => false,
            // A type of the program's own is made from itself and from what it has a `From` for.
            "Into" if args.first().is_some_and(|to| self.is_user(&con_name(&self.shallow(to)))) => {
                let to = self.shallow(&args[0]);
                !by_ref && con_name(&to) == name || self.impls.get("From").unwrap_or(&Vec::new()).iter().any(|i| {
                    let mut map = HashMap::new();
                    self.matches(&i.self_ty, &to, &mut map) && self.args_fit("From", &i.args, &vec![own.clone()], &to, &mut map) && self.bounds_hold(&i.bounds, &map)
                })
            }
            _ => true,
        }
    }

    // `T: PartialEq` is `T: PartialEq<T>`.
    pub fn has_with_itself(&self, t: &Ty, trait_name: &str) -> bool {
        let compares = (trait_name == "PartialEq" || trait_name == "PartialOrd") && self.impls.contains_key(trait_name) || trait_name == "Sum" || trait_name == "Product" || OPERATORS[..20].contains(&trait_name);
        let known = self.resolved(t);
        let args = if compares && !has_var(&known) { vec![known] } else { Vec::new() };
        self.fits(t, trait_name, &args)
    }

    // `impl<R: Read> Read for &mut R`, which would only call itself here: `&mut R` is `R` in Ruby.
    pub fn forwards(&self, t: &Ty, trait_name: &str) -> bool {
        match self.shallow(t) {
            Ty::RefMut(x) if ["std::Read", "std::Write", "std::BufRead", "std::Seek", "std::fmt::Write", "Future"].contains(&trait_name) => {
                self.implements(&x, trait_name) || self.forwards(&x, trait_name)
            }
            _ => false,
        }
    }

    // A method of a trait itself, found for a slice only because a Vec has the trait.
    pub(super) fn only_for_vecs(&self, id: usize, t: &Ty) -> bool {
        let s = &self.sigs[id];
        let has = |i: &ImplInfo| !is_borrow(&i.self_ty) && !is_own(&i.self_ty) && !other_list(&i.self_ty, t) && self.matches(&i.self_ty, t, &mut HashMap::new());
        s.user && s.in_trait && is_slice(t) && self.impls.get(&s.trait_name).is_some_and(|l| !l.iter().any(has))
    }

    // Is there an impl of a program's trait for this very list, be it a Vec or a slice, and not just for the other kind?
    pub fn has_exact_impl(&self, t: &Ty, trait_name: &str) -> bool {
        let t = &self.shallow(t);
        self.own_trait(trait_name) && self.impls.get(trait_name).is_some_and(|l| l.iter().any(|i| {
            let mut map = HashMap::new();
            i.user && !other_list(&i.self_ty, t) && self.matches(&i.self_ty, t, &mut map) && self.bounds_hold(&i.bounds, &map)
        }))
    }

    // `trait Ext: Shape` with `impl<T: Shape + ?Sized> Ext for T`: a `dyn Shape` has what is in Ext, but not in its table.
    pub fn beside_table(&self, c: &Callee) -> bool {
        let sig = &self.sigs[c.sig];
        match strip(&c.self_ty) {
            Ty::Con(n, _) if sig.in_trait && sig.user && self.traits.contains_key(&sig.trait_name) => {
                n.strip_prefix("dyn ").is_some_and(|tr| !self.trait_reaches(tr, &sig.trait_name))
            }
            _ => false,
        }
    }

    pub fn trait_reaches(&self, from: &str, to: &str) -> bool {
        if from == to || (to == "Iterator" && ["DoubleEndedIterator", "ExactSizeIterator"].contains(&from)) {
            return true;
        }
        match self.traits.get(from) {
            Some(t) => t.supers.iter().any(|s| self.trait_reaches(&con_name(s), to)),
            None => false,
        }
    }

    pub fn derives(&self, name: &str, what: &str) -> bool {
        let what = what.to_string();
        if let Some(s) = self.structs.get(name) {
            return s.derives.contains(&what);
        }
        if let Some(e) = self.enums.get(name) {
            return e.derives.contains(&what);
        }
        false
    }

    pub fn is_copy(&self, t: &Ty) -> bool {
        match t {
            Ty::Ref(_) => true,
            Ty::Con(n, args) => {
                if is_int(n) || is_float(n) || ["bool", "char", "()", "ThreadId", "TypeId", "Infallible"].contains(&n.as_str()) {
                    return true;
                }
                match n.as_str() {
                    "tuple" | "Option" | "Reverse" | "Result" | "Poll" | "Bound" | "ControlFlow" => args.iter().all(|a| self.is_copy(a)),
                    "Array" | "MaybeUninit" | "ManuallyDrop" => self.is_copy(&args[0]),
                    "*ptr" | "NonNull" | "PhantomData" | "Layout" | "fnptr" | "fnitem" => true,
                    "Ordering" => true,
                    // Derived, it asks the same of every type parameter: a `Full<Vec<i32>>` still has a list to drop.
                    _ if args.is_empty() => self.derives(n, "Copy") || self.is_user(n) && self.impls.contains_key("Copy") && self.has_bounded_impl(t, "Copy"),
                    _ => {
                        // Lists as nested types ask the same over and over.
                        let key = if has_var(t) { String::new() } else { format!("{}: copied", show(t)) };
                        if let Some(known) = self.proved.borrow().get(&key) {
                            return *known;
                        }
                        let answer = if self.derives(n, "Copy") {
                            args.iter().all(|a| self.is_copy_arg(a))
                        } else {
                            self.is_user(n) && self.impls.contains_key("Copy") && self.has_bounded_impl(t, "Copy")
                        };
                        if !key.is_empty() {
                            self.proved.borrow_mut().insert(key, answer);
                        }
                        answer
                    }
                }
            }
            Ty::Var(v) => self.kinds[*v] != 'a',
            _ => false,
        }
    }

    pub(super) fn is_copy_arg(&self, t: &Ty) -> bool {
        match self.shallow(t) {
            Ty::Fn(_, _) => true, // a function; that a closure owns something is not in its type
            Ty::Tag(_, x) => self.is_copy_arg(&x),
            // The 3 of `Grid<T, 3>`
            Ty::Con(n, a) if a.is_empty() && !n.starts_with(|c: char| c.is_alphabetic() || c == '(') => true,
            Ty::Con(n, _) if n == "true" || n == "false" => true,
            t => self.is_copy(&t),
        }
    }

    // The same, and what the impl asks of its type parameters is true too.
    pub(super) fn has_bounded_impl(&self, t: &Ty, trait_name: &str) -> bool {
        self.has_impl(t, trait_name) && {
            let t = self.shallow(t);
            let name = name_in(&t);
            self.impls[trait_name].iter().any(|i| {
                let mut map = HashMap::new();
                i.user && i.could_be(name) && self.matches(&i.self_ty, &t, &mut map) && self.bounds_hold(&i.bounds, &map)
            })
        }
    }

    pub fn has_impl(&self, t: &Ty, trait_name: &str) -> bool {
        // Asked all the time, and mostly the answer is no.
        let Some(heads) = self.heads.get(trait_name) else { return false };
        let t = self.shallow(t);
        let name = name_in(&t);
        if name != "_" && !heads.contains(name) && !heads.contains("*") {
            return false;
        }
        self.impls[trait_name].iter().any(|i| i.user && i.could_be(name) && self.matches(&i.self_ty, &t, &mut HashMap::new()))
    }

    // The trait, this one or one above it, that has an associated type of that name.
    pub(super) fn who_declares(&self, tr: &str, args: &[Ty], name: &str) -> Option<Ty> {
        let mut todo = vec![(tr.to_string(), args.to_vec())];
        while let Some((tr, args)) = todo.pop() {
            if self.traits.get(&tr)?.assoc.iter().any(|a| a.name == name) {
                return Some(Ty::Con(tr, args));
            }
            todo.extend(self.supers_of(&tr, &args).into_iter().filter(|(s, _)| self.traits.contains_key(s)));
        }
        None
    }

    // `impl Iterator for &mut Words`, where Words is none itself.
    pub fn only_by_mut(&self, t: &Ty) -> bool {
        let t = self.shallow(t);
        let Ty::RefMut(x) = &t else { return false };
        self.is_user(&con_name(&self.shallow(x))) && self.has_impl(&t, "Iterator") && !self.has_impl(x, "Iterator")
    }

    // `impl<I: Iterator> IntoIterator for I`: the program's own iterators, and a `&mut` to one, are what `into_iter` gives.
    // (All of std's are one type here anyway.)
    pub(super) fn iterates_itself(&self, t: &Ty) -> bool {
        let t = self.shallow(t);
        let own = match &t {
            Ty::RefMut(x) => self.shallow(x),
            _ => t.clone(),
        };
        self.is_user(&con_name(&own)) && (self.has_impl(&t, "Iterator") || own != t && self.has_impl(&own, "Iterator"))
    }

    // `Visitable<NodeId = N>`, where NodeId belongs to a supertrait: which one?
    pub(super) fn declares(&self, tr: &str, name: &str) -> Option<String> {
        let def = self.traits.get(tr)?;
        if def.assoc.iter().any(|a| a.name == name) {
            return Some(tr.to_string());
        }
        def.supers.iter().find_map(|s| self.declares(&con_name(s), name))
    }

    // <t as _>::name
    pub fn project(&self, t: &Ty, name: &str, of: Option<&Ty>) -> Option<Ty> {
        let Some(tr) = of.filter(|tr| !self.reading && self.is_user_trait(&con_name(tr))) else { return self.project_now(t, name, of) };
        // A parser made of parsers made of parsers: every level asks its parts several times over.
        let (t, tr) = (self.resolved(t), self.resolved(tr));
        let open = has_var(&t) || has_var(&tr);
        let key = if open { format!("{:?} {} {:?}", t, name, tr) } else { format!("{} {} {}", show(&t), name, show(&tr)) };
        let known = if open { &self.projected_so_far } else { &self.projected };
        if let Some(found) = known.borrow().get(&key) {
            return found.clone();
        }
        let found = self.project_now(&t, name, Some(&tr)).map(|t| if open { t } else { untag(&t) });
        known.borrow_mut().insert(key, found.clone());
        found
    }

    pub(super) fn project_now(&self, t: &Ty, name: &str, of: Option<&Ty>) -> Option<Ty> {
        let own = self.root(t);
        if is_own(&own) {
            // (With `impl<T: DecodeValue> Decode for T { type Error = T::Error; }`, a Box's Error is not that when DecodeValue's is meant.)
            let asked = of.map(|tr| con_name(tr)).filter(|tr| self.is_user_trait(tr)).map(|tr| self.declares(&tr, name).unwrap_or(tr));
            for i in self.with_assoc.get(name).unwrap_or(&Vec::new()) {
                if asked.as_ref().is_some_and(|tr| *tr != i.trait_name) {
                    continue;
                }
                let mut map = HashMap::new();
                let about = i.user && (is_own(&i.self_ty) || matches!(i.self_ty, Ty::Param(_)));
                if about && self.matches(&i.self_ty, &own, &mut map) && self.bounds_hold(&i.bounds, &map) {
                    let a = i.assoc.iter().find(|a| a.name == name)?;
                    map.insert("Self".to_string(), own.clone());
                    return Some(self.renormalize(&subst(&a.ty, &map)));
                }
            }
            if let (Ty::Con(n, x), "Target") = (&own, name) {
                if n == "Box" || n == "Arc" {
                    return Some(x[0].clone());
                }
            }
            return self.project(&peel_one(&own), name, of);
        }
        let t = self.shallow(t);
        match &t {
            Ty::Var(_) | Ty::Param(_) | Ty::Proj(_, _, _) => return None,
            _ => {}
        }
        if let Ty::Con(n, args) = &t {
            // `dyn Tree<Value = T>` says it itself.
            let named = format!("={}", name);
            if let Some(Ty::Con(_, to)) = args.iter().find(|a| n.starts_with("dyn ") && is_con(a, &named)) {
                return Some(to[0].clone());
            }
            // `trait Small: Tree<Value = u8>`
            if let Some(tr) = n.strip_prefix("dyn ") {
                let mut todo = vec![tr.to_string()];
                while let Some(def) = todo.pop().and_then(|tr| self.traits.get(&tr)) {
                    for s in &def.supers {
                        if let Some(Ty::Con(_, to)) = payload(s).iter().find(|a| is_con(a, &named)) {
                            let map = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                            return Some(self.renormalize(&subst(&to[0], &map)));
                        }
                        todo.push(con_name(s));
                    }
                }
            }
        }
        let (tr, args) = match of {
            Some(Ty::Con(n, args)) => (n.clone(), args.clone()),
            _ => (String::new(), Vec::new()),
        };
        // `DoubleEndedIterator`'s Item is Iterator's.
        let owner = if ["DoubleEndedIterator", "ExactSizeIterator", "FusedIterator"].contains(&tr.as_str()) && !self.is_user_trait(&tr) { "Iterator".to_string() } else { self.declares(&tr, name).unwrap_or(tr.clone()) };
        let owner = owner.as_str();
        let none = Vec::new();
        let list = self.with_assoc.get(name).unwrap_or(&none);
        let open = args.iter().any(|a| has_var(&self.resolved(a)));
        let mut later = false;
        // Of `impl Tr for [X]` and `impl Tr for Vec<X>`, first the one that is meant. The same goes for `Tr<&[X]>`.
        let roughly = |i: &&ImplInfo| other_list(&i.self_ty, &t) || i.trait_name == owner && i.args.iter().zip(&args).any(|(h, w)| other_list(h, &self.resolved(w)));
        for i in list.iter().filter(|i| !roughly(i)).chain(list.iter().filter(|i| roughly(i))) {
            if !owner.is_empty() && i.trait_name != owner || !i.could_be(name_in(&t)) {
                continue;
            }
            if let Some(a) = i.assoc.iter().find(|a| a.name == name) {
                let mut map = HashMap::new();
                if self.matches(&i.self_ty, &t, &mut map) && self.args_fit(&i.trait_name, &i.args, &args, &t, &mut map) && self.bounds_hold(&i.bounds, &map) {
                    // `<U2 as Add<_>>::Output`, with an impl for each kind of number: what is added decides.
                    let another = |o: &&ImplInfo| {
                        let mut map = HashMap::new();
                        o.trait_name == i.trait_name && o.could_be(name_in(&t)) && (o.self_ty != i.self_ty || o.args != i.args)
                            && self.matches(&o.self_ty, &t, &mut map) && self.args_fit(&o.trait_name, &o.args, &args, &t, &mut map) && self.bounds_hold(&o.bounds, &map)
                    };
                    if open && !owner.is_empty() && list.iter().any(|o| another(&o)) {
                        return None;
                    }
                    self.settle_map(&i.bounds, &mut map);
                    if self.reading && i.bounds.iter().any(|g| !map.contains_key(&g.name) && within(&a.ty, &g.name)) {
                        return None; // `Result<U, E>`, of which only the bounds say what they are: not before those are known
                    }
                    map.insert("Self".to_string(), t.clone());
                    let found = self.renormalize(&subst(&a.ty, &map));
                    // `impl<O, A: Parser<Out = O>> Parser for Choice<A>`, and nobody knows A's yet.
                    return if !self.reading && has_param(&found) { None } else { Some(found) };
                }
                later = later || open && !owner.is_empty() && self.matches(&i.self_ty, &t, &mut HashMap::new());
            }
        }
        if later {
            return None; // `<G as Index<_>>::Output`: it depends
        }
        if !owner.is_empty() && self.is_user_trait(owner) {
            return None; // `<P as Parser<_>>::Error` is none of std's
        }
        match name {
            "=Idx" => match &t {
                Ty::Con(n, _) if is_int(n) => Some(t.clone()),
                // What a range, or a pair of Bounds, is measured in.
                Ty::Con(n, args) if (is_range(&t) || n == "tuple") && !args.is_empty() => match self.shallow(&args[0]) {
                    Ty::Con(b, a) if b == "Bound" => a.first().map(|x| strip(x)),
                    other => Some(other),
                },
                _ => None,
            },
            "IntoFuture" => Some(t.clone()),
            "IntoIter" if self.iterates_itself(&t) => Some(t.clone()),
            "Item" | "IntoIter" => {
                let item = self.item_of(&t)?;
                Some(if name == "Item" { item } else if self.iter_kinds { self.with_kind("", "into_iter", &t, con1("Iter", item)) } else { con1("Iter", item) })
            }
            "Error" if self.is_user(&con_name(&t)) => None,
            "Unsigned" => Some(con(&format!("u{}", &con_name(&t)[1..]))),
            "Signed" => Some(con(&format!("i{}", &con_name(&t)[1..]))),
            "Bytes" => Some(array_ty(con("u8"), int_bits(&con_name(&t)) as usize / 8, false)),
            "Output" if tr == "SliceIndex" && !args.is_empty() => match (&t, self.shallow(&args[0])) {
                (_, list) if is_range(&t) || is_con(&t, "tuple") => Some(list),
                (_, Ty::Con(_, item)) => item.first().cloned(),
                _ => None,
            },
            "Output" if tr == "Index" || tr == "IndexMut" || tr.is_empty() && ["Vec", "Array", "VecDeque"].contains(&con_name(&t).as_str()) => match &t {
                Ty::Con(n, _) if n != "HashMap" && n != "BTreeMap" && args.first().is_some_and(|i| is_con(i, "_") || matches!(self.shallow(i), Ty::Var(v) if self.kinds[v] == 'a') || matches!(self.shallow(i), Ty::Param(_) | Ty::Proj(_, _, _))) => None,
                Ty::Con(n, of) if n == "Vec" || n == "Array" || n == "VecDeque" => {
                    let part = args.first().is_some_and(|i| is_range(&self.shallow(i)));
                    of.first().map(|x| if part { slice_of(x.clone()) } else { x.clone() })
                }
                Ty::Con(n, of) if n == "HashMap" || n == "BTreeMap" => of.get(1).cloned(),
                Ty::Con(n, _) if n == "String" || n == "str" => Some(con("str")),
                _ => None,
            },
            "Output" => match &t {
                Ty::Con(n, args) if n == "Future" => Some(args[0].clone()),
                Ty::Fn(_, r) => Some(result_of(r)),
                Ty::Ref(x) | Ty::RefMut(x) if tr == "FnOnce" => self.project(x, name, of),
                Ty::RefMut(x) if tr == "Future" || is_con(&strip(&self.shallow(x)), "Future") => self.project(x, name, of), // also what `pin!` makes
                _ if self.is_user(&con_name(&t)) => None,
                _ => Some(strip(&t)),
            },
            "Target" => match &t {
                Ty::Con(n, args) if n == "Vec" && !is_slice(&t) => Some(slice_of(args[0].clone())),
                Ty::Con(n, _) if n == "String" => Some(con("str")),
                Ty::Con(n, _) if n == "std::PathBuf" => Some(con("std::Path")),
                Ty::Con(n, _) if n == "std::OsString" => Some(con("std::OsStr")),
                Ty::Con(n, _) if n == "std::CString" => Some(con("std::CStr")),
                _ => self.deref_step(&t),
            },
            "Err" => Some(con(parse_error(&con_name(&t)))),
            "Error" => Some(con("TryFromIntError")),
            "Owned" => Some(match &t {
                Ty::Con(n, a) if is_slice(&t) => Ty::Con(n.clone(), vec![a[0].clone()]), // a Vec
                Ty::Con(n, _) if n == "str" => con("String"),
                _ => t.clone(),
            }),
            _ => None,
        }
    }

    // Projections inside a type may have become solvable once parameters are filled in.
    pub fn renormalize(&self, t: &Ty) -> Ty {
        match t {
            Ty::Proj(b, name, of) => {
                let b = self.renormalize(b);
                let of = of.as_ref().map(|t| Box::new(self.renormalize(t)));
                self.projection(b, name, of)
            }
            Ty::Con(n, _) if n.starts_with("#?") => self.lower(t),
            _ => with_parts(t, &|x| self.renormalize(x)),
        }
    }

    // `Bar(0)` leads to something only as a `Bar<u8>` if that is what the `impl Deref` is for: then it is one.
    pub(super) fn step_into(&mut self, t: &Ty) -> Option<Ty> {
        if let Ty::Con(n, args) = self.bare(t) {
            if !args.is_empty() && self.impls.contains_key("Deref") && self.is_user(n) && has_var(&self.resolved(t)) {
                self.settled_by(t, &con("Deref"));
            }
        }
        self.deref_step(t)
    }

    pub fn deref_step(&self, t: &Ty) -> Option<Ty> {
        if self.holds_boxes {
            if let Ty::Con(n, args) = self.root(t) {
                if n == HELD {
                    return Some(args[0].clone());
                }
            }
        }
        let t = self.shallow(t);
        match &t {
            Ty::Ref(x) | Ty::RefMut(x) => Some(*x.clone()),
            Ty::Con(n, args) => match n.as_str() {
                "Rc" | "Ref" | "RefMut" | "PeekMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" | "Lazy" | "Cow" | "ManuallyDrop" | "*ptr" => Some(args[0].clone()),
                "dyn Deref" | "dyn DerefMut" => args.iter().find(|a| is_con(a, "=Target")).map(|a| payload(a)[0].clone()),
                _ => {
                    for i in self.impls.get("Deref")? {
                        let mut map = HashMap::new();
                        if i.user && self.matches(&i.self_ty, &t, &mut map) {
                            let target = i.assoc.iter().find(|a| a.name == "Target")?;
                            if let Ty::Con(_, params) = &i.self_ty {
                                // What is a type parameter out here is one behind the pointer as well.
                                for (p, a) in params.iter().zip(args) {
                                    if let (Ty::Param(name), Ty::Tag(_, _)) = (p, self.stem(a)) {
                                        map.insert(name.clone(), self.tagged(a));
                                    } else if let (Ty::Param(name), true) = (p, is_mark(self.root(a), "Pin")) {
                                        map.insert(name.clone(), a.clone());
                                    }
                                }
                            }
                            return Some(subst(&target.ty, &map));
                        }
                    }
                    None
                }
            },
            _ => None,
        }
    }

    // What iterating over a value of this type yields.
    pub fn item_of(&self, t: &Ty) -> Option<Ty> {
        let item = self.item_in(t)?;
        Some(match self.tag_of(t) {
            Some(tag) => self.item_for(&tag, item),
            None => item,
        })
    }

    pub(super) fn item_for(&self, tag: &str, item: Ty) -> Ty {
        if !tag.starts_with('&') {
            return self.with_tag(tag, "Item", item);
        }
        // `where &'a T: IntoIterator<Item = &'a U>`
        let said = self.promises(tag).into_iter().find_map(|b| match b {
            Ty::Con(n, args) if args.len() == 1 && std_assoc(&n, "Item") => Some(args[0].clone()),
            _ => None,
        });
        said.filter(|x| self.full_own(x) == self.full_own(&item)).unwrap_or(item)
    }

    // `Pair::<u8, _> { a, .. }`
    pub(super) fn pat_args(&mut self, p: &Pat, t: &Ty) {
        let (Some(gens), Ty::Con(_, args)) = (self.pat_gens.get(&p.id).cloned(), t) else { return };
        for (g, a) in gens.iter().zip(args) {
            let low = self.lower(g);
            let g = self.holes(&low);
            self.unify(a, &g);
        }
    }

    // What `dyn Tr<args>` yields, if Tr is an iterator and more.
    pub(super) fn dyn_item(&self, trait_name: &str, args: &Vec<Ty>) -> Option<Ty> {
        let def = self.traits.get(trait_name)?;
        let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
        def.supers.iter().find_map(|s| {
            let Ty::Con(n, inner) = self.lower(s) else { return None };
            let inner: Vec<Ty> = inner.iter().map(|a| subst(a, &map)).collect();
            match n.as_str() {
                "Iterator" | "DoubleEndedIterator" | "ExactSizeIterator" => inner.first().cloned(),
                _ => self.dyn_item(&n, &inner),
            }
        })
    }

    // `t` is `<tag>::name`: worth remembering if something is promised about it.
    pub(super) fn with_tag(&self, tag: &str, name: &str, t: Ty) -> Ty {
        let key = format!("{}::{}", tag, name);
        // `trait Float { type Int: Int<Unsigned = Self::Int>; }`: what is promised of an Int asks what an Int is.
        let deep = self.tagging.get();
        if tag.starts_with('&') || deep > 3 {
            return t;
        }
        self.tagging.set(deep + 1);
        if !self.given.is_empty() && name != "Item" {
            // `T: Has<Part = U>` or `T: Has<Part = u8>`: then that is what it is.
            let part = format!("={}", name);
            let said = self.promises(tag).into_iter().find_map(|b| match b {
                Ty::Con(_, args) => args.into_iter().find(|a| is_con(a, &part)).map(|a| payload(&a)[0].clone()),
                _ => None,
            });
            if let Some(said) = said.filter(|x| self.full_own(x) == self.full_own(&t)) {
                self.tagging.set(deep);
                return said;
            }
        }
        let bare = self.promises(&key).is_empty();
        self.tagging.set(deep);
        if bare { t } else { Ty::Tag(key, Box::new(t)) }
    }

    pub(super) fn item_in(&self, t: &Ty) -> Option<Ty> {
        let t = self.shallow(t);
        match &t {
            Ty::Ref(inner) | Ty::RefMut(inner) => {
                let is_mut = match &t {
                    Ty::RefMut(_) => true,
                    _ => false,
                };
                let i = self.shallow(inner);
                let wrap = |x: &Ty| if is_mut { mut_to(x.clone()) } else { ref_to(x.clone()) };
                match &i {
                    Ty::Con(n, args) => match n.as_str() {
                        "Vec" | "Array" | "VecDeque" | "LinkedList" | "HashSet" | "BTreeSet" | "Option" | "Result" | "BinaryHeap" | "Slice" => Some(wrap(&args[0])),
                        "HashMap" | "BTreeMap" => Some(tuple(vec![ref_to(args[0].clone()), wrap(&args[1])])),
                        _ => {
                            let own = if self.only_by_mut(&t) { "Iterator" } else { "IntoIterator" };
                            for imp in self.impls.get(own).unwrap_or(&Vec::new()) {
                                let mut map = HashMap::new();
                                if self.matches(&imp.self_ty, &t, &mut map) {
                                    if let Some(a) = imp.assoc.iter().find(|a| a.name == "Item") {
                                        self.settle_map(&imp.bounds, &mut map);
                                        return Some(subst(&a.ty, &map));
                                    }
                                }
                            }
                            self.item_of(&i)
                        }
                    },
                    Ty::Ref(_) | Ty::RefMut(_) => self.item_of(&i),
                    _ => None,
                }
            }
            Ty::Con(n, args) => match n.as_str() {
                "Vec" | "Array" | "VecDeque" | "LinkedList" | "Iter" | "Range" | "RangeInclusive" | "RangeFrom" | "HashSet" | "BTreeSet" | "Option" | "Result" | "BinaryHeap" | "Receiver" => {
                    Some(args[0].clone())
                }
                "HashMap" | "BTreeMap" => Some(tuple(args.clone())),
                "Rc" | "Ref" | "RefMut" | "PeekMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" => self.item_of(&ref_to(args[0].clone())),
                _ if n.starts_with("dyn ") => self.dyn_item(&n[4..], args),
                _ => {
                    // An iterator around an iterator around an iterator: what the innermost has, all ask, each several times.
                    let key = if args.is_empty() || self.reading || !is_closed(&t) { String::new() } else { format!("{} Item", show(&t)) };
                    if let Some(known) = self.projected.borrow().get(&key) {
                        return known.clone();
                    }
                    let found = self.item_by_impl(&t);
                    if !key.is_empty() {
                        self.projected.borrow_mut().insert(key, found.clone());
                    }
                    found
                }
            },
            _ => None,
        }
    }
    fn item_by_impl(&self, t: &Ty) -> Option<Ty> {
        for trait_name in ["Iterator", "IntoIterator"] {
            for imp in self.impls.get(trait_name).unwrap_or(&Vec::new()) {
                let mut map = HashMap::new();
                if self.matches(&imp.self_ty, t, &mut map) {
                    if let Some(a) = imp.assoc.iter().find(|a| a.name == "Item") {
                        self.settle_map(&imp.bounds, &mut map);
                        return Some(self.renormalize(&subst(&a.ty, &map)));
                    }
                }
            }
        }
        None
    }
}
