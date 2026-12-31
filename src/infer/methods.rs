// Calls of methods, and what their arguments say about the types.
use super::*;

// `char_indices` gives a CharIndices.
pub(super) fn camel(name: &str) -> String {
    name.split('_').map(|w| w[..1].to_uppercase() + &w[1..]).collect()
}

impl Cx {
    pub(super) fn method(&mut self, e: &Expr, recv: &Expr, name: &str, gens: &Vec<Ty>, args: &Vec<Expr>) -> Ty {
        let outer = self.asked_at.replace(e.id);
        let only = self.only_of.replace("");
        let t = self.method_in(e, recv, name, gens, args);
        self.only_of.set(only);
        self.asked_at.set(outer);
        let made = self.raw(&t);
        if ["as_ref", "as_mut", "into_ref", "as_deref_mut"].contains(&name) && matches!(made, Ty::Ref(_) | Ty::RefMut(_)) && self.is_pinned(&self.types[recv.id]) {
            let made = if let (Ty::RefMut(x), true) = (&made, !name.ends_with("_mut")) { ref_to((**x).clone()) } else { made };
            return con1("Pin", made); // and what that has as methods
        }
        if name.starts_with("as_pin_") && matches!(made, Ty::Ref(_) | Ty::RefMut(_)) {
            return con1("Pin", made); // SyncView's
        }
        if let ("as_deref_mut", Ty::Con(n, args)) = (name, &made) {
            // The target of a `&mut i32` is the number.
            if let Some(Ty::RefMut(inner)) = args.first().map(|a| self.raw(a)) {
                let inner = self.raw(&inner);
                if ["Option", "Result"].contains(&n.as_str()) && matches!(inner, Ty::RefMut(_)) {
                    let mut args = args.clone();
                    args[0] = inner;
                    return Ty::Con(n.clone(), args);
                }
            }
        }
        if self.given.is_empty() { t } else { self.still_promised(e, recv, name, t) }
    }

    // What `x.clone()` and `x.deref()` give, for an x of a type parameter.
    fn still_promised(&mut self, e: &Expr, recv: &Expr, name: &str, t: Ty) -> Ty {
        let tr = match name {
            "as_ref" => "AsRef",
            "as_mut" => "AsMut",
            "borrow" => "Borrow",
            "borrow_mut" => "BorrowMut",
            "into" => "Into",
            _ => "",
        };
        if !tr.is_empty() {
            // For a `T: AsRef<U>`, what there is of a U.
            let Some(tag) = self.tag_of(&self.types[recv.id]) else { return t };
            let to = self.promises(&strip_tag(&tag)).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if (n == tr || tr == "Borrow" && n == "BorrowMut") && a.len() == 1 => Some(self.tagged(&a[0])),
                _ => None,
            });
            let Some(to) = to.filter(|to| matches!(to, Ty::Tag(_, _))) else { return t };
            return match self.raw(&t) {
                Ty::Ref(x) if name != "into" && self.full_own(&x) == self.full_own(&to) => ref_to(to),
                Ty::RefMut(x) if name != "into" && self.full_own(&x) == self.full_own(&to) => mut_to(to),
                _ if name == "into" && self.full_own(&t) == self.full_own(&to) => to,
                _ => t,
            };
        }
        if let ("index" | "index_mut", Ty::Ref(x) | Ty::RefMut(x)) = (name, &t) {
            // `T: Index<usize, Output = U>` gives a `&U`.
            let of = self.promised_output(recv, "Index", (**x).clone());
            return if let Ty::Ref(_) = &t { ref_to(of) } else { mut_to(of) };
        }
        let copies = ["clone", "to_owned", "max", "min", "clamp"].contains(&name);
        if !copies && name != "deref" && name != "deref_mut" {
            return if op_trait(name).is_empty() { t } else { self.promised_output(recv, op_trait(name), t) };
        }
        // (A `clone` of the program's may give a String that has nothing to do with the T, even if that is a String.)
        if copies && self.res.get(&e.id).is_some_and(|r| self.gives_another(&self.sigs[r.callee.sig])) {
            return t;
        }
        let mut of = self.lent_param(&self.types[recv.id]);
        let mut led = false;
        if copies && matches!(of, Ty::Tag(_, _)) {
            // (A T that has none itself leads to something that has.)
            if let Some(to) = self.way_by_promises(&of, name).and_then(|mut way| way.pop()) {
                (of, led) = (to, true);
            }
        }
        if copies {
            // A copy of a T is a T, or the larger one of two, also if the T has a `clone` that the program wrote.
            return match &of {
                // (which has made it a T by now)
                Ty::Tag(_, _) if led && matches!(self.raw(&t), Ty::Con(_, _) | Ty::Ref(_)) && self.full_own(&of) == self.full_own(&t) => of,
                Ty::Tag(n, _) if !matches!(self.stem(&t), Ty::Tag(_, _)) && !matches!(self.raw(&t), Ty::Var(_)) && self.full_own(&of) == self.full_own(&t) => Ty::Tag(n.clone(), Box::new(t)),
                // (`max` of two Boxes said what is in them.)
                Ty::Tag(_, _) if (led || name != "clone" && name != "to_owned") && matches!(self.raw(&t), Ty::Con(_, _)) && self.full(&of) == self.full(&t) => of,
                _ => t,
            };
        }
        // Of what an `impl Deref<Target = impl Shape>` leads to, all that is known is that it is a Shape.
        match (self.raw(&t), self.promised_target(&of)) {
            (Ty::Ref(_), Some(to)) => ref_to(to),
            (Ty::RefMut(_), Some(to)) => mut_to(to),
            _ => t,
        }
    }

    // Has a trait of the program's a `clone` or `max` that gives something else than a Self?
    fn gives_another(&self, s: &Sig) -> bool {
        s.user && self.own_trait(&s.trait_name) && !gives_self(&s.ret) && !names_self(&s.ret)
    }

    // Is there a `Self` in what this method of a trait gives, or a `Self::Item`? An `impl Deref<Target = Self::Item>` counts.
    pub(super) fn gives_more(&self, s: &Sig) -> bool {
        names_self(&s.ret) || gives_self(&s.ret) || s.bounds.iter().any(|g| g.name.starts_with("impl#ret") && g.bounds.iter().any(names_self))
    }

    pub(super) fn is_pinned(&self, t: &Ty) -> bool {
        match self.raw(t) {
            Ty::Ref(x) | Ty::RefMut(x) => self.is_pinned(&x),
            t => is_mark(&t, "Pin"),
        }
    }

    // Is this a Pin that has a method by that name itself? `get_ref` is there for a `Pin<&T>` only, `as_ref` for both, the others for a `Pin<&mut T>`.
    pub(super) fn has_pins_own(&self, t: &Ty, name: &str) -> bool {
        match self.raw(t) {
            Ty::Ref(x) | Ty::RefMut(x) => self.has_pins_own(&x, name),
            Ty::Con(n, of) if n == "Pin" => match self.raw(&of[0]) {
                Ty::Ref(_) => name == "get_ref" || name == "as_ref",
                Ty::RefMut(_) => name != "get_ref",
                t if is_mark(&t, "Box") => name == "as_ref" || name == "as_mut",
                Ty::Con(_, _) => false,
                _ => true,
            },
            _ => false,
        }
    }

    // Is it std's index, even next to an `impl Index<Id> for Vec<T>`? (Whatever a program adds is for types of its own.)
    fn is_plain_index(&mut self, on: &Ty, name: &str, index: &Expr) -> bool {
        let theirs = self.lookup(on, name);
        if theirs.is_empty() || theirs.iter().any(|i| !self.sigs[*i].trait_name.starts_with("Index") || self.own_trait(&self.sigs[*i].trait_name)) {
            return theirs.is_empty();
        }
        let t = self.infer(index);
        match self.shallow(&strip(&self.shallow(&t))) {
            Ty::Var(v) => self.kinds[v] != 'a',
            t => !self.is_user(&con_name(&t)),
        }
    }

    // `small.into_iter().rev()` as a `Rev<IntoIter<[T; 16]>>`: that says what is reversed, also to a chain that leads there.
    pub(super) fn wrapped_by(&self, want: &Ty, name: &str) -> Option<Ty> {
        match self.bare(want) {
            Ty::Con(n, a) if n == "Iter" && a.len() > 1 => match &a[1] {
                Ty::Con(by, of) if by == name => of.first().cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    pub(super) fn method_in(&mut self, e: &Expr, recv: &Expr, name: &str, gens: &Vec<Ty>, args: &Vec<Expr>) -> Ty {
        let want = self.want.take();
        let around = want.as_ref().and_then(|w| self.wrapped_by(w, name));
        if around.is_some() && matches!(&recv.kind, ExprKind::Method(_, _, _, _)) {
            self.want = around.clone();
        }
        let given = if name == "into_iter" { self.called_on.get(&e.id).cloned() } else { None };
        let rt = match given {
            Some(t) => {
                let low = self.lower(&t);
                let t = self.holes(&low);
                self.check(recv, &t);
                t
            }
            None if self.done.remove(&recv.id) => self.types[recv.id].clone(),
            None => self.infer(recv),
        };
        self.only_of.set(self.of_std.get(&e.id).copied().unwrap_or(""));
        if let Some(of) = &around {
            self.unify(&rt, of);
        }
        // What is known already comes first. `name.as_deref().unwrap_or(&x)`: what as_deref leads to is
        // not for x to say. `edge.into_ends()`: which impl that is depends on what edge is.
        if name == "unwrap_or_default" || name == "map_err" || !self.pending.is_empty() && has_var(&self.resolved(&rt)) {
            self.solve_pending();
        }
        let own = self.shallow(&strip(&self.shallow(&rt)));
        // (What follows about a name of std's is not about a method of the program's.)
        let (mine, theirs) = self.is_contested_by(&rt, name, e.line);
        let lent = if self.given.is_empty() || !name.starts_with("index") { rt.clone() } else { self.lent_param(&rt) };
        if !mine && args.len() == 1 && (name == "index" || name == "index_mut") && ["Vec", "Array", "VecDeque", "String", "str", "HashMap", "BTreeMap"].contains(&con_name(&own).as_str()) && (theirs || self.by_bound(&lent, name).is_none() && (self.has_promised(&lent, name) || self.is_plain_index(&own, name, &args[0]))) {
            // `list.index(i)`, with the trait in scope, is `&list[i]`.
            self.types.push(unit());
            let place = Expr { id: self.types.len() - 1, line: e.line, kind: ExprKind::Index(Box::new(recv.clone()), Box::new(args[0].clone())) };
            let t = self.index(&place, recv, &args[0]);
            self.types[place.id] = t.clone();
            self.indexed.insert(place.id);
            self.derefs.insert(e.id, place);
            return if name == "index" { ref_to(t) } else { mut_to(t) };
        }
        if !mine && args.is_empty() && (name == "deref" || name == "deref_mut") && (self.given.is_empty() || theirs || !self.by_bound(&rt, name).is_some_and(|(i, _, _)| self.own_trait(&self.sigs[i].trait_name))) {
            if !self.known(&own) && !self.reveal_with_usual(&own, e.line) {
                if let Some(t) = self.promised_target(&own) {
                    return if name == "deref" { ref_to(t) } else { mut_to(t) }; // (see `reveal`: nobody will write this)
                }
            }
            if let Some(stars) = self.stars(&rt, name == "deref_mut", theirs) {
                let mut place = recv.clone();
                for t in stars {
                    self.types.push(t);
                    place = Expr { id: self.types.len() - 1, line: e.line, kind: ExprKind::Unary("*".to_string(), Box::new(place)) };
                }
                let t = self.types[place.id].clone();
                self.derefs.insert(e.id, place);
                return if name == "deref" { ref_to(t) } else { mut_to(t) };
            }
        }
        let own_fmt = |cx: &Cx| cx.lookup_all(&strip(&cx.shallow(&rt)), "fmt").iter().any(|i| !FMT_TRAITS.contains(&cx.sigs[*i].trait_name.as_str()));
        let mut by = rt.clone();
        let mut res = if !mine && name == "fmt" && (args.len() == 1 || own_fmt(self)) {
            self.find_fmt(e, &rt)
        } else {
            // An array used to iterate over references when asked by method call, and a boxed slice did until 2024.
            let (edition, own) = if name == "into_iter" { (self.edition(e.id), self.own(&rt)) } else { (2024, unit()) };
            let boxed = is_mark(&own, "Box") && is_slice(&self.shallow(&rt));
            // Not where the type is a parameter: `I: IntoIterator` is what it is in every edition.
            let refs = !mine && self.tag_of(&rt).is_none() && (edition < 2021 && is_mark(&own, "Array") || edition < 2024 && boxed);
            if refs { by = ref_to(rt.clone()) }
            if self.passes_own(&rt, name) {
                self.hides.replace(con_name(&strip(&self.shallow(&strip(&self.shallow(&rt))))));
            }
            let found = self.find_method(&by, name, e.line);
            self.hides.borrow_mut().clear();
            found
        };
        if !self.sigs[res.callee.sig].user && self.sigs[res.callee.sig].owner == "Vec" {
            if crate::heap::OF_LISTS.contains(&name) && res.chain.iter().any(|t| is_con(&strip(&self.shallow(t)), "std::VecIn")) {
                die(e.line, &format!("`{}` of a Vec with an allocator of the program's is not supported", name));
            }
            if self.asked && ["to_vec", "to_owned"].contains(&name) {
                // `items.to_vec()` asks the program's allocator: `std::copied(&items)`.
                let mut made = Vec::new();
                let of = vec!["std::heap::copied".to_string()];
                for kind in [ExprKind::Path(Path { segs: of.clone(), canon: of, gens: Vec::new(), owner_gens: Vec::new(), owner: None }), ExprKind::Ref(false, Box::new(recv.clone()))] {
                    self.types.push(unit());
                    made.push(Expr { id: self.types.len() - 1, line: e.line, kind });
                }
                let items = made.pop().unwrap();
                self.types.push(unit());
                let call = Expr { id: self.types.len() - 1, line: e.line, kind: ExprKind::Call(Box::new(made.remove(0)), vec![items]) };
                let t = self.infer(&call);
                self.derefs.insert(e.id, call);
                return t;
            }
        }
        let target = if mine { None } else { self.as_ref_target(&rt, name, &res) };
        if let Some(target) = &target {
            // `T: AsRef<[u8]>`: a String gives its bytes, whatever its own `as_ref` would.
            let own = con_name(&strip(&self.shallow(&rt)));
            let target = &self.shallow(target);
            let text = (own == "str" || own == "String") && is_con(target, "Vec");
            if text || (own == "String" && is_con(target, "str")) {
                let id = self.under("str", if text { "as_bytes" } else { "as_str" });
                let id = if id.is_empty() { self.under("String", "as_str") } else { id };
                res = self.found(id[0], con(&own), vec![self.shallow(&rt)], false);
                while let Some(next) = self.deref_step(&res.chain[res.chain.len() - 1]) {
                    res.chain.push(self.shallow(&next));
                }
            }
        }
        // (Of a T, it is std's if it was not promised. Whatever else the type at hand has by that name was not meant.)
        let settled = !self.given.is_empty() && !self.sigs[res.callee.sig].user && self.sealed_in(&rt).is_some_and(|t| self.shallow(t) == res.recv);
        if res.bound.is_none() && self.sigs[res.callee.sig].name == name && !settled {
            let mut ids = self.lookup(&res.recv, name);
            ids.retain(|i| !self.sigs[*i].user || self.sigs[*i].self_kind != SelfKind::Static);
            let s = self.sigs[res.callee.sig].clone();
            if s.user {
                // Which trait it is of has been decided; which of the impls has not.
                ids.retain(|i| self.sigs[*i].trait_name == s.trait_name && self.sigs[*i].self_kind == s.self_kind);
            } else {
                ids.retain(|i| !self.sigs[*i].user || !self.own_trait(&self.sigs[*i].trait_name));
            }
            if (ids.len() > 1 || ids.len() == 1 && self.std_way(&res.recv, &ids).is_some()) && !args.is_empty() {
                let t = self.infer(&args[0]);
                res.callee.sig = self.pick(&res.recv, &ids, &vec![t], e.line);
            }
        }
        if args.len() == 1 && !op_trait(name).is_empty() && self.sigs[res.callee.sig].user && !self.is_user(&con_name(&res.recv)) {
            // `4.rem(3)`, where the program has `impl Rem<Mask> for usize`
            let t = self.infer(&args[0]);
            let number = match self.shallow(&strip(&self.shallow(&t))) {
                Ty::Var(v) => self.kinds[v] != 'a',
                Ty::Con(n, _) => is_int(&n) || is_float(&n),
                _ => false,
            };
            if number && self.is_user(&con_name(&strip(&self.sigs[res.callee.sig].params[0]))) {
                match self.prelude("Any", name).first() {
                    Some(id) => res.callee.sig = *id,
                    None => die(e.line, &format!("`{}` as a method on a number, next to the program's own `{}`, is not supported: write the operator", name, op_trait(name))),
                }
            }
        }
        // `T: As<u8> + As<f32>`, or a `where Sampler: Draws<A> + Draws<B>`
        if let (Some(bound), Some(tag)) = (&res.bound, res.chain.last().and_then(|t| self.tag_of(t).or_else(|| self.known_as(t)))) {
            let (bound, tag) = (bound.clone(), strip_tag(&tag));
            if self.promises(&tag).iter().filter(|b| con_name(b) == con_name(&bound)).count() > 1 {
                let first = args.first().map(|x| self.infer(x));
                if let Some((id, bound)) = self.told_twice(&tag, &res.recv, &bound, name, first.as_ref()) {
                    res.callee.sig = id;
                    res.bound = bound;
                }
            }
        }
        let once = self.traits.get(&self.sigs[res.callee.sig].trait_name).is_some_and(|t| t.generics.is_empty()); // (`trait Mine { fn into(&self) }`)
        if args.is_empty() && (name == "into" || name == "try_into") && self.sigs[res.callee.sig].user && !once {
            // `impl TryInto<Circle> for Shape` and `impl TryInto<Square> for Shape`: what is wanted decides, now or later.
            let of = self.sigs[res.callee.sig].trait_name.clone();
            let mut ids = self.lookup_all(&res.recv, name);
            ids.retain(|i| self.sigs[*i].user && self.sigs[*i].trait_name == of && !self.sigs[*i].in_trait);
            if ids.len() > 1 {
                let gives = match (&want, result_args(&self.sigs[ids[0]].ret)) {
                    (Some(w), _) => w.clone(),
                    (None, Some(first)) => {
                        let same = ids.iter().all(|i| result_args(&self.sigs[*i].ret).is_some_and(|r| r[1] == first[1]));
                        let error = if same && !has_inside(&first[1], &|x| matches!(x, Ty::Param(_))) { first[1].clone() } else { self.fresh() };
                        Ty::Con("Result".to_string(), vec![self.fresh(), error])
                    }
                    _ => self.fresh(),
                };
                self.turned.push((e.id, ids, res.recv.clone(), gives.clone()));
                self.res.insert(e.id, res);
                self.solve_turned(false);
                return gives;
            }
        }
        if let (true, true, true, Some(w)) = (args.is_empty() && !mine, ["as_ref", "as_mut", "borrow", "borrow_mut"].contains(&name), self.sigs[res.callee.sig].user, &want) {
            // `impl AsRef<[T]> for Array<T, N>` and `impl AsRef<[T; 4]>`: what is wanted tells them apart.
            let w = self.resolved(w);
            let mut ids = if has_var(&w) { Vec::new() } else { self.lookup_all(&res.recv, name) };
            ids.retain(|i| {
                let s = &self.sigs[*i];
                let mut map = HashMap::new();
                s.user && !s.in_trait && self.matches(&s.self_ty, &res.recv, &mut map) && {
                    let ret = subst(&s.ret, &map);
                    !other_list(&ret, &w) && self.matches(&ret, &w, &mut map) && self.bounds_hold(&s.bounds, &map)
                }
            });
            if let [id] = ids.as_slice() {
                res.callee.sig = *id;
            } else if ids.is_empty() && !has_var(&w) && !self.is_user(&con_name(&res.recv)) {
                res.callee.sig = self.under("Any", name)[0]; // an array as a slice, whatever else the program sees in it
            }
        }
        let open = want.as_ref().is_none_or(|w| has_var(&self.resolved(w)));
        if args.is_empty() && open && !mine && res.bound.is_none() && ["AsRef", "AsMut", "Borrow", "BorrowMut"].contains(&self.sigs[res.callee.sig].trait_name.as_str()) && self.sigs[res.callee.sig].user {
            // `match name.as_ref() { "x" => .. }`, next to an `impl AsRef<Raw> for String`: the same.
            let mut ids = self.lookup_all(&res.recv, name);
            ids.retain(|i| self.sigs[*i].user && !self.sigs[*i].in_trait && self.sigs[*i].trait_name == self.sigs[res.callee.sig].trait_name);
            if !ids.is_empty() && !self.is_user(&con_name(&res.recv)) {
                ids.push(self.under("Any", name)[0]);
            }
            if ids.len() > 1 {
                let to = self.fresh();
                let gives = if name.ends_with("mut") { mut_to(to) } else { ref_to(to) };
                self.turned.push((e.id, ids, res.recv.clone(), gives.clone()));
                self.res.insert(e.id, res);
                return gives;
            }
        }
        // `let x = 5; x.name(); takes_u8(x)`: which `name` that is shows later.
        if let Some(decl) = self.of_number(&res.recv, res.callee.sig).or_else(|| self.undecided(&res, args)) {
            res.callee.sig = decl;
            res.bound = None;
        }
        let mut i = self.inst(res.callee.sig, Some(res.recv.clone()), gens);
        let s = &self.sigs[i.callee.sig];
        if s.user && s.in_trait && (self.own_trait(&s.trait_name) || moves_bytes(&s.trait_name)) && std::iter::once(&res.recv).chain(&i.callee.args[..s.n_impl]).any(|t| has_var(&self.resolved(t))) {
            // `Some(3).say()`: there may be only one type that has the trait.
            let tr = Ty::Con(s.trait_name.clone(), i.callee.args[..s.n_impl].to_vec());
            self.pending.push(Pending::Bound(res.recv.clone(), tr));
        }
        if let (Some(b), Some(tag)) = (&res.bound, res.chain.last().and_then(|t| self.tag_of(t))) {
            // What a bound's method gives back can be `Self::SerializeMap`, of which more is promised.
            let decl = self.in_trait(&con_name(b), name).into_iter().find(|d| self.sigs[*d].in_trait && self.gives_more(&self.sigs[*d]));
            if let (Some(d), false) = (decl, tag.starts_with('&')) {
                let told = self.inst(d, Some(Ty::Tag(tag, Box::new(res.recv.clone()))), gens);
                for (a, b) in told.params.iter().zip(&i.params) {
                    self.unify(a, b);
                }
                self.unify(&told.ret, &i.ret);
                i.ret = told.ret;
            }
        }
        res.callee = i.callee.clone();
        if let (Ty::Con(n, args), Some(tag), "into_iter") = (self.shallow(&i.ret), self.tag_of(&rt), name) {
            if n == "Iter" {
                let mut args = args;
                args[0] = self.item_for(&tag, args[0].clone());
                i.ret = Ty::Con(n, args);
            }
        }
        if let Some(b) = &res.bound {
            self.settle_bound(&i.callee, b);
        }
        if name == "start_bound" || name == "end_bound" {
            // `R: RangeBounds<usize>`, even where R is `..` and has no index of its own.
            let index = self.tag_of(&rt).and_then(|tag| self.promises(&strip_tag(&tag)).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if n == "RangeBounds" && !a.is_empty() => Some(a[0].clone()),
                _ => None,
            }));
            if let Some(t) = index {
                self.unify(&i.ret, &con1("Bound", ref_to(t)));
            }
        }
        self.relate(&i.callee);
        let sig = self.sigs[i.callee.sig].clone();
        let prelude = !sig.user;
        self.hoped = want.filter(|_| !args.is_empty()).map(|w| (i.ret.clone(), w));
        if ["PtrTo", "Pin"].contains(&sig.owner.as_str()) && ["set", "write"].contains(&name) && i.params.len() == 1 {
            // `pin.set(State::Done { output })`: there it says which State.
            if let Some(place) = if sig.owner == "Pin" { Some(res.recv.clone()) } else { self.deref_step(&res.recv) } {
                self.unify(&i.params[0], &place);
            }
        }
        if prelude && name.starts_with("map_unchecked") {
            // `pin.map_unchecked_mut(|x| ..)`: x is what is pinned.
            if let (Some(Ty::Fn(ps, _)), Some(place)) = (i.params.first().map(|p| self.shallow(p)), self.deref_step(&self.own(&rt))) {
                if let Ty::Ref(x) | Ty::RefMut(x) = self.shallow(&ps[0]) {
                    self.unify(&x, &place);
                }
            }
        }
        self.loosen_extend(i.callee.sig, &res.recv, &mut i.params);
        if prelude && sig.owner == "Vec" && (name == "join" || name == "connect") {
            // What goes between lists is no `&str`, even if it leads to one.
            let of = payload(&self.shallow(&res.recv)).first().cloned();
            if of.is_some_and(|t| self.known(&t) && self.joined(&t).is_some_and(|t| !is_con(&t, "String"))) {
                i.params[0] = self.fresh();
            }
        }
        self.check_args(args, &i.params);
        let r = i.ret;
        if prelude {
            let mut inner = find_mut(&r);
            for p in &i.params {
                let p = self.shallow(p);
                if let Ty::Fn(_, _) = &p {
                    inner = inner.or(find_mut(&p));
                }
            }
            if let (Some(t), true) = (inner, sig.owner != "PtrTo") {
                self.mut_inner.insert(e.id, t);
            }
        }
        let item = match &res.recv {
            Ty::Con(_, a) if !a.is_empty() => a[0].clone(),
            _ => unit(),
        };
        let owner = sig.owner.clone();
        let r = if prelude && self.borrows_only(&res, name, args, &r) { Ty::Con("Iter".to_string(), vec![self.item_of(&r).unwrap(), con("borrowed")]) } else { r };
        let r = if prelude && self.iter_kinds { self.with_kind(&owner, name, if name == "into_iter" { &by } else { &res.recv }, r) } else { r };
        let r = if self.shots && sig.user { self.of_whom(&res.callee, r) } else { r };
        self.res.insert(e.id, res);
        if name == "clone" && args.is_empty() && !mine && !self.gives_another(&sig) {
            // A copy of a T is a T. (If that is a `&Box<X>`, only the reference is copied: so says what was found.)
            let own = match self.raw(&rt) {
                Ty::Ref(_) if self.full_own(&r) == self.full_own(&rt) => unit(),
                Ty::Ref(x) | Ty::RefMut(x) => self.raw(&x),
                other => other,
            };
            // (An `impl Deref<Target = T>` has no Clone, also if it is a Box: that was a copy of what it leads to.)
            let led = !self.given.is_empty() && self.is_written_as_param(&rt) && self.std_promise(&rt, name, SelfKind::Value).is_none();
            if (is_own(&own) || is_mark(&own, "Pin")) && !led {
                return own;
            }
        }
        if !prelude {
            return r;
        }
        if ["get", "get_mut", "get_unchecked", "get_unchecked_mut"].contains(&name) && !args.is_empty() && (owner == "Vec" || owner == "VecDeque") {
            let at = self.types[args[0].id].clone();
            if cuts(&self.shallow(&at)) {
                self.unify(&at, &con1("Range", con("usize")));
                self.mut_inner.remove(&e.id);
                let whole = slice_of(item);
                let part = if name.ends_with("_mut") { mut_to(whole) } else { ref_to(whole) };
                return if name.contains("unchecked") { part } else { con1("Option", part) };
            }
            self.unify(&at, &con("usize"));
        }
        if name.starts_with("get_disjoint") && owner == "Vec" {
            if let Some(Ty::Con(_, n)) = args.first().map(|a| self.shallow(&self.types[a.id])) {
                if is_range(&self.shallow(&n[0])) {
                    self.unify(&n[0], &con1("Range", con("usize")));
                    self.mut_inner.remove(&e.id);
                    let parts = Ty::Con("Array".to_string(), vec![mut_to(con1("Vec", item)), n[1].clone()]);
                    return if name == "get_disjoint_mut" { Ty::Con("Result".to_string(), vec![parts, con("GetDisjointMutError")]) } else { parts };
                }
                self.unify(&n[0], &con("usize"));
            }
        }
        match name {
            // Through the program's own Deref.
            "as_deref" | "as_deref_mut" if owner == "Option" || owner == "Result" => {
                let from = strip(&self.shallow(&item));
                let to = match &from {
                    Ty::Con(n, _) if n == "String" => Some(con("str")),
                    Ty::Con(n, args) if n == "Vec" && !is_slice(&from) => Some(slice_of(args[0].clone())),
                    Ty::Con(n, _) if self.is_user(n) || name == "as_deref" && (is_guard(n) || ["Rc", "Cow", "Lazy", "ManuallyDrop"].contains(&n.as_str())) => self.deref_step(&from),
                    _ => unmark(&self.raw(&item)).filter(|_| is_mark(&self.raw(&item), "Box")),
                };
                if let Some(to) = to.as_ref().filter(|to| is_any(&strip(&self.full(to)))) {
                    self.mut_inner.insert(e.id, to.clone());
                }
                if to.is_some() {
                    if let (Some(to), Ty::Con(n, mut args)) = (to, self.shallow(&r)) {
                        args[0] = if name == "as_deref" { ref_to(to) } else { mut_to(to) };
                        return Ty::Con(n, args);
                    }
                }
            }
            // A `Box<MaybeUninit<T>>` becomes a `Box<T>`.
            "assume_init" if owner == "MaybeUninit" && is_mark(&self.raw(&rt), "Box") => return con1("Box", r),
            "collect" => self.pending.push(Pending::Collect(r.clone(), item)),
            // `(Vec<_>, Vec<_>)`: both are the same collection, of what comes along.
            "partition" if owner == "Iter" => {
                if let Ty::Con(_, both) = &r {
                    self.pending.push(Pending::Extend(both[0].clone(), item));
                }
            }
            "into" => self.into_it(&rt, &r),
            "hasher" => {
                if let Ty::Con(_, a) = self.res[&e.id].recv.clone() {
                    let last = a.get(if owner == "HashMap" { 2 } else { 1 }).cloned();
                    return ref_to(last.unwrap_or(con("std::RandomState")));
                }
            }
            "try_into" => {
                // `v[1..5]` is a slice, and only its borrow can be converted.
                let slice = match &recv.kind {
                    ExprKind::Index(_, _) => is_con(&self.shallow(&rt), "Vec"),
                    _ => false,
                };
                return self.try_result(if slice { ref_to(rt.clone()) } else { rt.clone() }, &r);
            }
            "sum" | "product" => self.pending.push(Pending::Total(r.clone(), item, if name == "sum" { "Sum" } else { "Product" })),
            "parse" => {
                if let Ty::Con(_, a) = &r {
                    let err = self.fresh();
                    self.pending.push(Pending::Parse(a[0].clone(), err.clone()));
                    return Ty::Con("Result".to_string(), vec![a[0].clone(), err]);
                }
            }
            // `slice::Iter<T>` is an Iter of `&T`, and what is left of it is a `&[T]`.
            "as_slice" | "into_slice" if owner == "Iter" => match self.shallow(&item) {
                Ty::Ref(x) => return ref_to(slice_of(*x)),
                Ty::RefMut(x) => return if name == "as_slice" { ref_to(slice_of(*x)) } else { mut_to(slice_of(*x)) },
                _ => {}
            },
            // A copy of a T is a T.
            "clone" if args.is_empty() => {
                let mut of = self.tagged(&rt);
                if let (Ty::Ref(x), true) = (&of, self.full(&of) != self.full(&r)) {
                    of = self.tagged(x);
                }
                if let (Ty::Tag(n, _), true) = (&of, self.full(&of) == self.full(&r)) {
                    return Ty::Tag(n.clone(), Box::new(r));
                }
            }
            "as_ref" if owner == "Any" && is_con(&strip(&self.shallow(&rt)), "Iter") => {
                // What is left of a list, as with `as_slice`.
                let item = match self.item_of(&strip(&self.shallow(&rt))).map(|t| self.shallow(&t)) {
                    Some(Ty::Ref(x) | Ty::RefMut(x)) => *x,
                    Some(x) => x,
                    None => self.fresh(),
                };
                return ref_to(slice_of(item));
            }
            "borrow" | "borrow_mut" if owner == "Any" && target.is_some() => {
                let to = target.unwrap_or_else(unit);
                return if name == "borrow" { ref_to(to) } else { mut_to(to) };
            }
            "as_mut" if owner == "Any" && target.is_some() && (is_dyn(&strip(&self.full(&rt))) || !self.known(&strip(&self.shallow(&rt)))) => return mut_to(target.unwrap_or_else(unit)),
            // `r.as_mut()`, for a `&mut Box<dyn Tr>`, is what is in the Box, and no place for another Box.
            "as_mut" if owner == "Any" && !is_mark(&self.raw(&strip_ref(&self.raw(&rt))), "Pin") && is_any(&strip(&self.full(&rt))) => {
                if let Some((_, inner)) = self.pointed_at(&rt, "as_mut") {
                    self.mut_inner.insert(e.id, inner.clone());
                    return mut_to(inner);
                }
            }
            "as_ref" if owner == "Any" => {
                if let Some((_, inner)) = self.pointed_at(&rt, "as_ref") {
                    return ref_to(inner);
                }
                if let Some(to) = target {
                    return ref_to(to);
                }
                let mut t = self.full(&rt);
                while let Some(next) = self.deref_step(&t) {
                    t = self.full(&next);
                }
                // `&Cell<[T; 3]>` is a `&[Cell<T>; 3]`, too.
                if let (Ty::Con(n, args), true) = (&t, ["Cell", "MaybeUninit"].contains(&con_name(&t).as_str()) && is_con(&payload(&t)[0], "Array")) {
                    let of = payload(&args[0]);
                    t = Ty::Con("Array".to_string(), [vec![con1(n, of[0].clone())], of[1..].to_vec()].concat());
                }
                if ["str", "String", "Vec", "Array"].contains(&con_name(&t).as_str()) || !native(&con_name(&t)).is_empty() {
                    let to = self.fresh();
                    self.pending.push(Pending::AsRef(to.clone(), t));
                    return ref_to(to);
                }
            }
            "read" if owner == "PtrTo" => return self.deref_step(&rt).unwrap(),
            "cloned" | "copied" => {
                let x = match self.shallow(&item) {
                    Ty::Ref(x) | Ty::RefMut(x) => *x,
                    other => other,
                };
                return match &r {
                    Ty::Con(_, a) if owner == "Result" => Ty::Con(owner, vec![x, a[1].clone()]),
                    _ => con1(&owner, x),
                };
            }
            "flatten" => {
                if owner == "Option" || owner == "Result" {
                    return self.shallow(&item);
                }
                return match self.item_of(&item) {
                    Some(i) => con1("Iter", i),
                    None => die(e.line, "cannot tell what `.flatten()` flattens"),
                };
            }
            "transpose" => {
                // Option<Result<T, E>> <-> Result<Option<T>, E>
                if let Ty::Var(_) = self.shallow(&item) {
                    let (x, err) = (self.fresh(), self.fresh());
                    self.unify(&item, &if owner == "Option" { Ty::Con("Result".to_string(), vec![x, err]) } else { con1("Option", x) });
                }
                if let Ty::Con(_, a) = self.shallow(&item) {
                    if owner == "Option" {
                        return Ty::Con("Result".to_string(), vec![con1("Option", a[0].clone()), a[1].clone()]);
                    }
                    if let Ty::Con(_, outer) = self.shallow(&rt) {
                        return con1("Option", Ty::Con("Result".to_string(), vec![a[0].clone(), outer[1].clone()]));
                    }
                }
            }
            "unzip" if owner == "Iter" => {
                if let (Ty::Con(_, a), Ty::Con(_, b)) = (self.shallow(&item), &r) {
                    self.pending.push(Pending::Extend(b[0].clone(), a[0].clone()));
                    self.pending.push(Pending::Extend(b[1].clone(), a[1].clone()));
                }
            }
            "concat" | "join" | "connect" if owner == "Vec" => {
                let out = self.fresh();
                let sep = args.first().map(|a| self.types[a.id].clone()).unwrap_or(unit());
                self.pending.push(Pending::Join(item, sep, out.clone()));
                self.solve_pending();
                return out;
            }
            _ => {}
        }
        r
    }

    // What a list of these comes to: ["a", "b"].join(..) is a String, and [[1], [2]].join(..) a Vec.
    pub(super) fn joined(&self, item: &Ty) -> Option<Ty> {
        let mut t = strip(&self.shallow(item));
        // What counts is what it borrows as: a `Cow<str>` and an `Rc<str>` are text too.
        while let Ty::Con(n, args) = &t {
            if n != "Cow" && n != "Rc" {
                break;
            }
            t = strip(&self.shallow(&args[0]));
        }
        if let Some(lent) = self.lends_text(&t) {
            t = strip(&lent);
        }
        if is_con(&t, "str") || is_con(&t, "String") { Some(con("String")) } else { self.item_of(&t).map(|i| con1("Vec", i)) }
    }

    // Is `r`, the result of this library call, an iterator that owns nothing worth dropping?
    pub(super) fn borrows_only(&self, res: &Res, name: &str, args: &Vec<Expr>, r: &Ty) -> bool {
        let item = match self.shallow(r) {
            Ty::Con(n, a) if n == "Iter" && a.len() == 1 => a[0].clone(),
            _ => return false,
        };
        let is_free = |t: &Ty| match self.shallow(t) {
            Ty::Con(n, a) if n == "Iter" => a.len() > 1 && is_con(&a[1], "borrowed"),
            t if is_range(&t) => payload(&t).iter().all(|x| matches!(self.shallow(x), Ty::Var(_)) || self.is_copy(x)),
            other => self.is_copy(&other) || is_con(&strip(&other), "str"),
        };
        if name == "splice" {
            return false; // dropping it is what does the work
        }
        let small = is_free(&item);
        let from = self.shallow(&res.recv);
        let source = match self.sigs[res.callee.sig].self_kind {
            _ if is_con(&from, "Iter") => is_free(&from) || res.to_iter && is_range(&self.shallow(&res.chain[res.chain.len() - 1])),
            SelfKind::Shared => true,
            _ => small,
        };
        let holds = ["peekable", "flatten", "flat_map", "extract_if", "splice"].contains(&name);
        source && (small || !holds) && args.iter().all(|a| match &a.kind {
            ExprKind::Closure(_, _, is_move) => {
                let inner = match self.shallow(&self.types[a.id]) {
                    Ty::Fn(_, r) => self.shallow(&r),
                    other => other,
                };
                !*is_move && !(is_con(&inner, "Iter") && !is_free(&inner))
            }
            ExprKind::Path(p) if p.segs.len() > 1 || self.local(&p.segs[0]).is_none() => true,
            _ => is_free(&self.types[a.id]),
        })
    }
}
