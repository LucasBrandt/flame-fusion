// Questions that wait until more is known.
use super::*;
use crate::facts::LISTS;

impl Cx {
    pub(super) fn known(&self, t: &Ty) -> bool {
        match self.bare(t) {
            Ty::Con(n, args) if n == "gat~" => self.known(&args[0]),
            Ty::Var(v) => self.kinds[*v] != 'a',
            _ => true,
        }
    }

    // Which of several `impl Into<..>` it is, as soon as enough is known of what comes out; at the end the first that fits.
    pub(super) fn solve_turned(&mut self, last: bool) {
        for (at, mut ids, on, gives) in std::mem::take(&mut self.turned) {
            let std = ids.last().copied().filter(|i| self.sigs[*i].owner == "Any");
            let unknown = std.is_some() && matches!(self.shallow(&strip(&self.shallow(&gives))), Ty::Var(_));
            if unknown && !last {
                self.turned.push((at, ids, on, gives));
                continue;
            }
            ids.retain(|i| {
                let s = &self.sigs[*i];
                if std == Some(*i) || unknown {
                    return std == Some(*i);
                }
                let mut map = HashMap::new();
                self.matches(&s.self_ty, &on, &mut map) && self.matches(&subst(&s.ret, &map), &gives, &mut map)
            });
            if std.is_some() && ids.len() > 1 {
                ids.pop(); // what the program has for it goes first
            }
            if ids.is_empty() || ids.len() > 1 && !last {
                self.turned.push((at, ids, on, gives));
                continue;
            }
            let i = self.inst(ids[0], Some(on), &Vec::new());
            if std != Some(ids[0]) {
                self.unify(&i.ret, &gives);
            }
            if let Some(res) = self.res.get_mut(&at) {
                res.callee = i.callee;
            }
        }
    }

    // What is known by now of what became a trait object. It has to have that trait.
    pub(super) fn solve_objects(&mut self) {
        for (v, t) in std::mem::take(&mut self.objects) {
            if self.known(&Ty::Var(v)) { self.unify(&t, &Ty::Var(v)) } else { self.objects.push((v, t)) }
        }
    }

    // Nothing but a trait object is known of `t`, and now somebody asks something of it: then it is one, `?Sized` as it is.
    pub(super) fn settle_object(&mut self, t: &Ty) -> bool {
        let Ty::Var(v) = self.shallow(t) else { return false };
        let Some(i) = self.objects.iter().position(|(x, _)| self.shallow(&Ty::Var(*x)) == Ty::Var(v)) else { return false };
        let (_, object) = self.objects.remove(i);
        self.unify(&Ty::Var(v), &object);
        true
    }

    pub(super) fn solve_pending(&mut self) {
        if !self.turned.is_empty() {
            self.solve_turned(false);
        }
        if !self.objects.is_empty() {
            self.solve_objects();
        }
        let mut rounds = 0;
        while !self.pending.is_empty() && rounds < 6 {
            let todo = std::mem::take(&mut self.pending);
            let before = todo.len();
            for p in todo {
                self.solve(p);
            }
            if self.pending.len() == before {
                break;
            }
            rounds += 1;
        }
    }

    // `f::<I>(it: Peekable<I>)`: all that is left of `I` is what it iterates over.
    // An `impl Trait<X>` whose type nobody knows yet, where a `Trait<Y>` is needed: X is Y.
    pub(super) fn vouched(&mut self, of: &Ty, tr: &Ty) -> bool {
        let (Some(tag), Ty::Con(name, want)) = (self.tag_of(of), tr) else { return false };
        let all = self.promises(&tag);
        if all.iter().filter(|b| is_con(b, name)).count() > 1 {
            return false; // `T: From<A> + From<B>`
        }
        for b in all {
            if let Ty::Con(n, have) = &b {
                if n == name {
                    let (have, want) = (self.trait_args(n, have, of), self.trait_args(n, want, of));
                    for (h, w) in have.iter().zip(&want) {
                        if !is_con(h, "_") && !is_con(w, "_") {
                            self.unify(h, w);
                        }
                    }
                    return true;
                }
            }
        }
        false
    }

    // The same for `<impl Trait<Out = X> as Trait>::Out`.
    pub(super) fn vouched_type(&mut self, of: &Ty, name: &str, tr: Option<&Ty>, out: &Ty) -> bool {
        let Some(tag) = self.tag_of(of) else { return false };
        let key = format!("={}", name);
        for b in self.promises(&tag) {
            if let Ty::Con(n, have) = &b {
                if tr.is_none_or(|t| con_name(t) == *n) {
                    if let Some(Ty::Con(_, x)) = have.iter().find(|a| is_con(a, &key)) {
                        if let Some(t) = tr {
                            self.vouched(of, t);
                        }
                        self.unify(&x[0], out);
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn assume_iters(&mut self) {
        let mut found = Vec::new();
        for p in &self.pending {
            if let Pending::Assoc(of, name, tr, out) = p {
                let iterates = tr.as_ref().map(|t| ["Iterator", "IntoIterator"].contains(&con_name(t).as_str())).unwrap_or(true);
                if name == "Item" && iterates && matches!(self.shallow(of), Ty::Var(_)) && self.known(out) {
                    found.push((of.clone(), out.clone()));
                }
            }
        }
        for (of, out) in found {
            if !self.known(&of) {
                self.unify(&of, &con1("Iter", out));
            }
        }
        self.solve_pending();
    }

    pub(super) fn solve(&mut self, p: Pending) {
        match &p {
            Pending::Collect(target, item) => {
                if let Ty::Con(n, x) = self.raw(target) {
                    // Of all the things in a Box, only a `Box<[T]>` is made of items that are no text.
                    if n == "Box" && !self.known(&x[0]) && self.known(item) && !["char", "str", "String", "Cow"].contains(&con_name(&strip(&self.shallow(item))).as_str()) {
                        self.unify(&x[0], &slice_of(item.clone()));
                    }
                }
                // An impl of the program's own is found by the items.
                // If there is only one, it says what the items are: they may be collected, too.
                if self.known(target) {
                    let t = self.shallow(target);
                    if !self.known(item) && self.is_user(&con_name(&t)) && self.collectors(&t, item).len() != 1 {
                        return self.pending.push(p);
                    }
                    self.solve_collect(&t, item);
                    return;
                }
            }
            Pending::Extend(target, item) => {
                if self.known(target) {
                    let t = self.shallow(target);
                    if self.is_user(&con_name(&t)) {
                        self.pending.push(Pending::Bound(t, con1("Extend", item.clone())));
                    } else if let Some((own, given)) = self.open_items(&t) {
                        let whole = if given.len() == 1 { given[0].clone() } else { tuple(given.clone()) };
                        self.unify(&whole, item);
                        self.pending.push(Pending::Filled(own, given));
                    } else {
                        self.solve_collect(&t, item);
                    }
                    return;
                }
            }
            Pending::Filled(own, given) => {
                let known = |cx: &Cx, t: &Ty| !matches!(cx.raw(t), Ty::Var(v) if cx.kinds[v] == 'a');
                let lent = |cx: &Cx, t: &Ty| matches!(cx.raw(t), Ty::Ref(_));
                let pairs = || own.iter().zip(given);
                if pairs().any(|(o, g)| known(self, o) && !lent(self, o) && lent(self, g)) {
                    for (o, g) in pairs() {
                        let copied = match self.raw(g) {
                            Ty::Ref(x) => *x,
                            other => other,
                        };
                        self.unify(o, &copied);
                    }
                    return;
                }
                let copies = |cx: &Cx, t: &Ty| {
                    let t = cx.resolved(t);
                    matches!(&t, Ty::Ref(x) if has_var(x) || cx.is_copy(x))
                };
                if pairs().all(|(o, _)| known(self, o)) || given.iter().any(|g| known(self, g) && !copies(self, g)) {
                    pairs().for_each(|(o, g)| self.unify(o, g));
                    return;
                }
            }
            Pending::Spelled(x, t, lends) => {
                let Ty::Fn(params, ret) = t else { return };
                let known = |t: &Ty| self.known(&strip(&self.shallow(t)));
                if known(&params[0]) && (!lends || known(ret)) {
                    self.closure_of_path(x, t);
                    return;
                }
            }
            Pending::Parse(target, err) => {
                if self.known(target) {
                    let t = self.shallow(target);
                    let e = match self.project(&t, "Err", None) {
                        Some(e) => e,
                        None => con("ParseIntError"),
                    };
                    self.unify(err, &e);
                    return;
                }
            }
            Pending::Item(of, item) => {
                // (`&'a I: IntoIterator<Item = E>` waits for the I.)
                if self.known(&strip_ref(&self.shallow(of))) {
                    if let Some(i) = self.item_of(of) {
                        self.unify(item, &i);
                    }
                    self.wrapped_items(of);
                    return;
                }
            }
            Pending::Assoc(of, name, tr, out) if !self.known(of) && self.vouched_type(of, name, tr.as_deref(), out) => return,
            Pending::Assoc(of, name, tr, out) => {
                if let (Ty::Var(v), "=Idx") = (self.shallow(of), name.as_str()) {
                    if self.kinds[v] == 'i' {
                        self.unify(of, out); // `v[0]`: the 0 is what the list is indexed by
                        return;
                    }
                }
                if let (Ty::Con(n, both), "=Idx") = (strip(&self.shallow(of)), name.as_str()) {
                    // `(Bound::Excluded(3), Bound::Unbounded)`: both are of the same.
                    if n == "tuple" && both.len() == 2 {
                        for b in &both {
                            self.unify(b, &con1("Bound", out.clone()));
                        }
                        return;
                    }
                }
                // `<{integer} as Conv>::Out`: which integer may still come out.
                let some_number = matches!(self.shallow(of), Ty::Var(_)) && tr.as_ref().is_some_and(|tr| {
                    let all = self.impls.get(&con_name(tr));
                    all.is_some_and(|l| l.iter().filter(|i| self.matches(&i.self_ty, of, &mut HashMap::new())).count() > 1)
                });
                // `<List as At<_>>::Out`: which place decides which impl, so what the first of them says is no answer yet.
                let several = tr.as_deref().is_some_and(|tr| match tr {
                    Ty::Con(n, args) if self.is_user_trait(n) && args.iter().any(|a| !is_binding(a) && matches!(self.shallow(a), Ty::Var(_))) => {
                        let args = args.iter().filter(|a| !is_binding(a)).map(|a| self.resolved(a)).collect();
                        self.known(of) && self.impls_for(&self.resolved(of), n, &args).len() > 1
                    }
                    _ => false,
                });
                if self.known(of) && !some_number && !several {
                    let found = match self.raw(of) {
                        whole if is_con(&whole, "gat~") => Some(self.projection(whole, name, tr.clone())).filter(|t| !matches!(t, Ty::Proj(_, _, _))),
                        _ => self.project(of, name, tr.as_deref()),
                    };
                    let solved = found.is_some();
                    if let Some(t) = found {
                        let t = self.holes(&t);
                        self.unify(out, &t);
                    }
                    // Perhaps once more is known: `<fn(&str) -> _ as Parser<_>>::Error`.
                    let open = tr.as_ref().is_some_and(|tr| (self.is_user_trait(&con_name(tr)) || self.impls.contains_key(&con_name(tr))) && has_var(&self.resolved(tr))) || has_var(&self.resolved(of));
                    if solved || !open {
                        return;
                    }
                    if let Some(Ty::Con(n, args)) = tr.as_deref().filter(|tr| self.is_user_trait(&con_name(tr))) {
                        // Only one impl can be meant. What it calls `name` may still be open, but then it is
                        // that parameter of the impl's: `type Error = E`.
                        let (t, args) = (self.resolved(of), args.iter().filter(|a| !is_binding(a)).map(|a| self.resolved(a)).collect());
                        let found = self.impls_for(&t, n, &args);
                        if let (1, Some(a)) = (found.len(), found.first().and_then(|i| i.assoc.iter().find(|a| a.name == *name))) {
                            let map = self.adopt(&found[0], of, &t, n, &args);
                            let t = self.holes(&subst(&a.ty, &map));
                            self.unify(out, &t);
                            return;
                        }
                    }
                }
            }
            Pending::Join(item, sep, out) => {
                if self.known(item) {
                    if let Some(joined) = self.joined(item) {
                        // `lists.join(&Cow::Owned(vec![..]))` says what kind of a Cow that is.
                        if let (Ty::Ref(sep), "Vec", Some(one)) = (self.raw(sep), con_name(&joined).as_str(), payload(&joined).first()) {
                            if !is_slice(&self.raw(&sep)) && !matches!(self.shallow(&sep), Ty::Var(_)) {
                                self.unify(&sep, one);
                            }
                        }
                        self.unify(out, &joined);
                        return;
                    }
                }
            }
            Pending::Into(from, to) => {
                self.boxed_plainly(from, to);
                if !self.known(to) {
                    if let Some(tag) = self.tag_of(from) {
                        let target = self.promises(&tag).into_iter().find_map(|b| match b {
                            Ty::Con(n, a) if n == "Into" && !a.is_empty() => Some(a[0].clone()),
                            _ => None,
                        });
                        if let Some(t) = target {
                            self.unify(to, &t);
                        }
                    }
                }
                if self.known(from) && self.known(to) {
                    let whole = self.resolved(to);
                    let from = &self.resolved(from);
                    if self.is_user(&con_name(&whole)) && (has_var(&whole) || matches!(from, Ty::Var(_)) || has_var(from)) && !is_borrow(&whole) {
                        // `0u32.into()` as a `Node<_>`, or a `0` that is any kind of number: what there is
                        // a `From` for says which.
                        if self.settled_by(from, &con1("Into", whole)) {
                            return;
                        }
                    } else if has_var(&whole) && !matches!(from, Ty::Var(_)) && self.makes(from, &whole) {
                        // `impl From<PercentDecode<'a>> for Cow<'a, [u8]>`, wanted as a `Cow<_>`.
                        if self.settled_by(&whole, &con1("From", from.clone())) {
                            return;
                        }
                    } else {
                        self.solve_into(from, to);
                        return;
                    }
                }
            }
            Pending::TryInto(from, to, err) => {
                if self.known(from) && self.known(to) {
                    // `<[_; 2]>::try_from(items)`
                    if let (Ty::Con(n, a), Ty::Con(m, b)) = (strip(&self.shallow(from)), strip(&self.shallow(to))) {
                        if (n == "Vec" || n == "Array") && m == "Array" {
                            self.unify(&a[0], &b[0]);
                        }
                    }
                    let e = self.try_error(from, to);
                    self.unify(err, &e);
                    return;
                }
            }
            Pending::CowFrom(from, whole) => {
                if self.known(from) {
                    let from = strip(&self.shallow(from));
                    let to = match con_name(&from).as_str() {
                        "String" => con("str"),
                        "Vec" | "Array" => slice_of(self.item_of(&from).unwrap()),
                        "PathBuf" => con("Path"),
                        "CString" => con("CStr"),
                        "Cow" => return,
                        _ => from,
                    };
                    self.unify(whole, &to);
                    return;
                }
            }
            Pending::Reveal(c, name, v) => {
                if let Some(t) = self.reveal(c, name) {
                    self.unify(v, &t);
                    return;
                }
            }
            Pending::Bound(of, tr) if self.vouched(of, tr) => return,
            Pending::Bound(of, tr) => {
                if self.settled_by(of, tr) {
                    return;
                }
            }
            Pending::Try(t, out, ret, line) => {
                if self.known(t) {
                    let got = self.tried(t, ret, *line);
                    self.unify(out, &got);
                    return;
                }
            }
            Pending::Total(sum, item, tr) => {
                if self.known(sum) {
                    // A `Poly<_>`: the impl knows what of. As an `Option<Poly<_>>`, of what is in the items.
                    let (mut sum, mut item) = (self.shallow(sum), item.clone());
                    if let (Ty::Con(n, a), "Option" | "Result") = (&sum, con_name(&sum).as_str()) {
                        match strip(&self.shallow(&item)) {
                            Ty::Con(m, b) if m == *n => (sum, item) = (self.shallow(&a[0]), b[0].clone()),
                            _ => return,
                        }
                    }
                    if self.is_user(&con_name(&sum)) {
                        self.pending.push(Pending::Bound(sum, con1(tr, item)));
                    } else if let (Ty::Con(name, _), Ty::Ref(x)) = (&sum, self.shallow(&item)) {
                        // Only `Sum<&i32>` is there for an i32 made from references.
                        let own = self.impls.get(*tr).is_some_and(|list| list.iter().any(|i| i.user && (matches!(i.self_ty, Ty::Param(_)) || is_con(&i.self_ty, name))));
                        if !own && matches!(self.shallow(&x), Ty::Var(_)) {
                            self.unify(&x, &sum);
                        }
                    }
                    return;
                }
            }
            Pending::Compared(a, b, id, op) => {
                if self.known(&strip(&self.shallow(a))) && self.known(&strip(&self.shallow(b))) {
                    self.compare(*id, op, a, b);
                    return;
                }
            }
            Pending::AsRef(a, b) => {
                if self.known(a) {
                    return;
                }
                let _ = b;
            }
        }
        self.pending.push(p);
    }

    // What is left of `t` after a `?`, in something that returns `ret`.
    pub(super) fn tried(&mut self, t: &Ty, ret: &Ty, line: usize) -> Ty {
        let t = self.shallow(t);
        if let Some(a) = result_args(&t) {
            self.tries.push((a[1].clone(), ret.clone())); // what a closure returns may only show later
        }
        match t {
            Ty::Con(n, args) if n == "Option" || n == "Result" => args[0].clone(),
            Ty::Con(n, args) if n == "Poll" => match self.shallow(&args[0]) {
                Ty::Con(m, inner) if m == "Result" => con1("Poll", inner[0].clone()),
                Ty::Con(m, inner) if m == "Option" => match self.shallow(&inner[0]) {
                    Ty::Con(k, x) if k == "Result" => con1("Poll", con1("Option", x[0].clone())),
                    _ => die(line, "`?` needs a Result in this Poll"),
                },
                _ => die(line, "`?` needs a Result in this Poll"),
            },
            Ty::Con(n, args) if n == "ControlFlow" => args[1].clone(),
            _ => die(line, "`?` needs a Result or an Option"),
        }
    }

    // <to as TryFrom<from>>::Error
    pub(super) fn try_error(&self, from: &Ty, to: &Ty) -> Ty {
        let (f, t) = (con_name(&self.shallow(from)), con_name(&self.shallow(to)));
        if self.is_user(&t) || self.is_user(&f) {
            if let Some(list) = self.impls.get("TryFrom") {
                for i in list {
                    let mut map = HashMap::new();
                    if self.matches(&i.self_ty, to, &mut map) && i.args.iter().all(|a| self.matches(a, from, &mut map)) {
                        if let Some(a) = i.assoc.iter().find(|a| a.name == "Error") {
                            return subst(&a.ty, &map);
                        }
                    }
                }
            }
            return con("Infallible");
        }
        let sized = |n: &str| n.ends_with("size");
        let name = match (f.as_str(), t.as_str()) {
            ("Vec", "Array") if !is_borrow(&self.shallow(from)) => return self.shallow(from),
            ("Rc", "Rc") if f == t && show(&self.resolved(from)) != show(&self.resolved(to)) => return self.shallow(from),
            (_, "Array") => "TryFromSliceError",
            (_, "NonZero") => "TryFromIntError",
            ("Vec", "String") => "FromUtf8Error",
            ("char", "u8" | "u16") => "TryFromCharError",
            ("u8", "char") => "Infallible",
            (_, "char") => "CharTryFromError",
            _ if f == t => "Infallible",
            _ if !is_int(&f) || !is_int(&t) => "Infallible",
            _ if sized(&f) || (sized(&t) && (int_bits(&f) > 16 || f == "i16" && t == "usize")) => "TryFromIntError",
            _ if int_fits(&f, &t) && !(sized(&t) && f == "u16" && t == "isize") => "Infallible",
            _ => "TryFromIntError",
        };
        con(name)
    }

    // `impl<I: Iterator<Item = u8>> Iterator for Limited<I>`: what a `Limited` goes over is made of u8, too, and
    // so is the `repeat(0)` in it.
    pub(super) fn wrapped_items(&mut self, of: &Ty) {
        let whole = strip(&self.resolved(of));
        if !self.is_user(&con_name(&whole)) || !has_var(&whole) {
            return;
        }
        let mut found = Vec::new();
        let mut given = Vec::new();
        for i in self.impls.get("Iterator").cloned().unwrap_or_default() {
            let mut map = HashMap::new();
            if self.matches(&i.self_ty, &whole, &mut map) {
                for g in &i.bounds {
                    // The T of `impl<L: Iterator<Item = T>, R: Iterator<Item = T>, T> Iterator for Either<L, R>`
                    if !map.contains_key(&g.name) {
                        map.insert(g.name.clone(), self.fresh());
                    }
                }
                for (t, b) in bounds_in(&i.bounds) {
                    // `impl<K, F: FnMut() -> K> Iterator for Keys<K, F>`
                    if let (Ty::Fn(_, r), Ty::Fn(_, out)) = (&b, self.unreferenced(&subst(&t, &map))) {
                        if !has_proj(r) {
                            given.push((subst(r, &map), result_of(&out)));
                        }
                    }
                    if let Ty::Con(n, args) = &b {
                        if (n == "Iterator" || n == "IntoIterator") && !args.is_empty() {
                            found.push((subst(&t, &map), subst(&args[0], &map)));
                        }
                    }
                }
            }
        }
        for (r, out) in given {
            self.unify(&r, &out);
        }
        for (t, item) in found {
            let (t, item) = (self.holes(&t), self.holes(&item));
            self.pending.push(Pending::Item(t, item));
        }
    }

    // Conversions between std's containers keep the item type.
    // `6.into()` as a `Box<_>`: a Box of what else.
    fn boxed_plainly(&mut self, from: &Ty, to: &Ty) {
        if !is_own(self.root(to)) {
            return;
        }
        let (from, to) = (self.raw(from), self.raw(to));
        // (An error could also become a `Box<dyn Error>`.)
        let plain = match &from {
            Ty::Con(n, _) => is_int(n) || is_float(n) || n == "char" || n == "bool" || self.is_user(n) && !self.implements(&from, "Error"),
            Ty::Var(v) => self.kinds[*v] != 'a',
            _ => false,
        };
        if let (true, Ty::Con(_, a)) = (plain, &to) {
            self.unify(&a[0], &from);
        }
    }

    pub(super) fn solve_into(&mut self, from: &Ty, to: &Ty) {
        let (f, t) = (self.shallow(from), self.shallow(to));
        if let Ty::Con(m, b) = &t {
            let n = &con_name(&f);
            let a = b;
            if LISTS.contains(&n.as_str()) && LISTS.contains(&m.as_str()) {
                // (a `&[T]` is copied, item by item)
                let copied = match strip(&f) {
                    Ty::Con(_, x) if is_borrow(&f) && x.len() < 3 => x.first().cloned(),
                    _ => self.item_of(&f),
                };
                if let (Some(x), Some(y)) = (copied, self.item_of(&t)) {
                    self.unify(&y, &x);
                }
            } else if m == "Vec" && ["str", "String", "std::CString"].contains(&n.as_str()) {
                self.unify(&b[0], &con("u8"));
            } else if let (true, true, Ty::Con(_, x)) = (m == "Vec", n == "Cow", &f) {
                if let Some(x) = self.item_of(&x[x.len() - 1]) {
                    self.unify(&b[0], &x);
                }
            } else if m == "Cow" && n != "Cow" {
                // `text.into()` as a `Cow<_>`, and a text for an `I: Into<Cow<'a, S>>`: there is one for each kind of thing.
                let held = match n.as_str() {
                    "str" | "String" => con("str"),
                    "Vec" | "Array" => slice_of(self.item_of(&strip(&f)).unwrap_or_else(unit)),
                    "std::Path" | "std::PathBuf" => con("std::Path"),
                    "std::OsStr" | "std::OsString" => con("std::OsStr"),
                    "std::CStr" | "std::CString" => con("std::CStr"),
                    _ => return,
                };
                self.unify(&b[b.len() - 1], &held);
            } else if m == n && !is_borrow(&f) && b.len() == 1 && is_con(&self.shallow(&b[0]), m) && matches!(self.shallow(&payload(&f)[0]), Ty::Con(k, _) if k != *m) {
                self.unify(&b[0], &f); // an Arc as the `Arc<Arc<_>>` around it
            } else if m == n && !is_borrow(&f) && !(m == "Option" && has_var(&f)) {
                self.unify(&f, &t);
            } else if n.ends_with("NonZero") && is_int(m) {
                if let Some(x) = payload(&f).first().cloned() {
                    self.unify(&x, &t);
                }
            } else if ["Option", "Rc", "RefCell", "Cell", "Mutex", "RwLock", "OnceCell", "OnceLock", "UnsafeCell", "Poll"].contains(&m.as_str()) && (n != m || !is_con(&f, m)) {
                // &Option<T> becomes Option<&T>, &mut likewise.
                let inner = match &f {
                    Ty::Ref(x) | Ty::RefMut(x) if m == "Option" && is_con(&self.shallow(x), "Option") => {
                        let item = match self.shallow(x) {
                            Ty::Con(_, a) => a[0].clone(),
                            other => other,
                        };
                        if self.is_mut(&f) { mut_to(item) } else { ref_to(item) }
                    }
                    other => other.clone(),
                };
                self.unify(&b[0], &inner);
            }
            let _ = (a, b);
        }
    }

    // `list.extend(&more)` copies what is in there, or keeps the references: while the type of the list's own items is open,
    // both could be. These are the open types, and new ones for what will be given.
    fn open_items(&mut self, list: &Ty) -> Option<(Vec<Ty>, Vec<Ty>)> {
        const FILLED: [&str; 8] = ["Vec", "VecDeque", "LinkedList", "HashSet", "BTreeSet", "BinaryHeap", "HashMap", "BTreeMap"];
        let Ty::Con(n, own) = self.shallow(list) else { return None };
        if !FILLED.contains(&n.as_str()) || !own.iter().any(|t| matches!(self.raw(t), Ty::Var(v) if self.kinds[v] == 'a')) {
            return None;
        }
        let own: Vec<Ty> = own.into_iter().take(if n.ends_with("Map") { 2 } else { 1 }).collect();
        let given = own.iter().map(|_| self.fresh()).collect();
        Some((own, given))
    }

    // What `extend` takes, for a list of that type.
    pub(super) fn loosen_extend(&mut self, sig: usize, list: &Ty, params: &mut Vec<Ty>) {
        if self.sigs[sig].user || self.sigs[sig].name != "extend" || params.len() != 1 {
            return;
        }
        if let Some((own, given)) = self.open_items(&strip(&self.shallow(list))) {
            params[0] = con1("Iter", if given.len() == 1 { given[0].clone() } else { tuple(given.clone()) });
            self.pending.push(Pending::Filled(own, given));
        }
    }

    // Nobody has said what the lists are of: of what they were given.
    pub(super) fn fill_as_given(&mut self) {
        let (filled, rest): (Vec<Pending>, Vec<Pending>) = std::mem::take(&mut self.pending).into_iter().partition(|p| matches!(p, Pending::Filled(_, _)));
        self.pending = rest;
        if filled.is_empty() {
            return;
        }
        for p in filled {
            if let Pending::Filled(own, given) = p {
                own.iter().zip(&given).for_each(|(o, g)| self.unify(o, g));
            }
        }
        self.solve_pending();
    }

    pub(super) fn solve_collect(&mut self, target: &Ty, item: &Ty) {
        if let Ty::Con(n, args) = target {
            match n.as_str() {
                "HashMap" | "BTreeMap" => self.unify(&tuple(args.clone()), item),
                "Result" => {
                    let ok = self.fresh();
                    self.unify(&Ty::Con("Result".to_string(), vec![ok.clone(), args[1].clone()]), item);
                    self.pending.push(Pending::Collect(args[0].clone(), ok));
                }
                "Option" => {
                    let some = self.fresh();
                    self.unify(&con1("Option", some.clone()), item);
                    self.pending.push(Pending::Collect(args[0].clone(), some));
                }
                "String" | "()" => {}
                "Cow" if !is_slice(&args[args.len() - 1]) => {} // text
                "tuple" => {
                    let parts: Vec<Ty> = args.iter().map(|_| self.fresh()).collect();
                    self.unify(&tuple(parts.clone()), item);
                    for (a, p) in args.iter().zip(parts) {
                        self.pending.push(Pending::Extend(a.clone(), p));
                    }
                }
                _ if self.is_user(n) => {
                    let found = self.collectors(target, item);
                    if found.len() == 1 {
                        let s = self.sigs[found[0]].clone();
                        let map: HashMap<String, Ty> = s.generics.iter().map(|g| (g.clone(), self.fresh())).collect();
                        self.unify(&subst(&s.trait_args[0], &map), item);
                        self.unify(&subst(&s.self_ty, &map), target);
                    }
                }
                _ => {
                    if !args.is_empty() {
                        // (An `Rc<[T]>` and a `Cow<[T]>` have their items one level down.)
                        let made = self.resolved(&args[if n == "Cow" { args.len() - 1 } else { 0 }]);
                        let one = if is_slice(&made) { payload(&made)[0].clone() } else { made };
                        self.unify(&one, item);
                    }
                }
            }
        }
    }
}
