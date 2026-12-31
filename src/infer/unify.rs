// Type variables: unification, and types with everything filled in that is known by now.
use super::*;

impl Cx {
    pub(super) fn fresh_kind(&mut self, kind: char) -> Ty {
        self.bind.push(None);
        self.kinds.push(kind);
        Ty::Var(self.bind.len() - 1)
    }

    // `Two::B(ready(4))` as a `dyn Future<Output = u8>`: what the impl asks for says which number that is.
    fn has_as(&mut self, t: &Ty, tr: &str) {
        if self.is_user(&con_name(t)) && has_var(&self.resolved(t)) {
            self.pending.push(Pending::Bound(t.clone(), con(tr)));
        }
    }

    pub(super) fn fresh(&mut self) -> Ty {
        self.fresh_kind('a')
    }

    // The type of `return` and `panic!()`. That it is not a `()` only shows where types have sizes and names, or an impl for `!`.
    // `only`: nothing else will ever do.
    pub(super) fn never(&mut self, only: bool) -> Ty {
        let v = self.fresh();
        self.is_never(&v, only);
        v
    }

    pub(super) fn is_never(&mut self, t: &Ty, only: bool) {
        if !self.low && !self.enums.contains_key(NEVER) {
            return;
        }
        if let Ty::Var(v) = self.raw(t) {
            self.nevers.insert(v, only);
        }
    }

    // What an async closure gives to an `F: Fn() -> T`, which cannot lend it anything, is the future of another function: see
    // `Cx::path_of_code`. If it is `once` and written right there, it has only that one.
    fn by_call_once(&self, f: &Ty, once: bool) -> Ty {
        let (Ty::Con(n, args), false) = (f, once && self.direct) else { return f.clone() };
        let Some(Ty::Fn(ps, r)) = args.first().filter(|_| n == "closure") else { return f.clone() };
        let Ty::Con(future, how) = self.raw(r) else { return f.clone() };
        let id = how.get(1).filter(|_| future == "Future").map(con_name).unwrap_or_default();
        let is_lent = id.strip_prefix("@c").and_then(|id| id.split_once('x')).is_some_and(|(e, _)| e.parse().is_ok_and(|e: usize| self.async_closures.contains(&e)));
        if !is_lent {
            return f.clone();
        }
        Ty::Fn(ps.clone(), Box::new(Ty::Con(future, vec![how[0].clone(), con(&format!("{}~", id))])))
    }

    // The same behind all references.
    pub(super) fn unreferenced(&self, t: &Ty) -> Ty {
        let mut t = self.shallow(t);
        while let Ty::Ref(x) | Ty::RefMut(x) = &t {
            t = self.shallow(x);
        }
        t
    }

    // What a type is at the top, with variables and tags looked through.
    pub fn shallow(&self, t: &Ty) -> Ty {
        if matches!(t, Ty::Con(_, args) if args.is_empty()) {
            return t.clone(); // most of them
        }
        let t = self.root(t);
        match t {
            Ty::Con(n, args) if !args.is_empty() => match mark_of(n, args) {
                Mark::None => t.clone(),
                Mark::Shared => con1(unshared(n), args[0].clone()),
                _ => self.shallow(&args[0]),
            },
            _ => t.clone(),
        }
    }

    // `shallow` for a look, without a copy; an Arc is still called that.
    pub(super) fn bare<'a>(&'a self, t: &'a Ty) -> &'a Ty {
        let t = self.root(t);
        match t {
            Ty::Con(n, args) => {
                if args.is_empty() || matches!(mark_of(n, args), Mark::None | Mark::Shared) { t } else { self.bare(&args[0]) }
            }
            _ => t,
        }
    }

    // The same, but a Box or an Arc stays one.
    pub fn own(&self, t: &Ty) -> Ty {
        let t = self.root(t);
        match t {
            Ty::Con(n, args) if matches!(mark_of(n, args), Mark::Code | Mark::Quiet) => self.own(&args[0]),
            _ => t.clone(),
        }
    }

    pub(super) fn raw(&self, t: &Ty) -> Ty {
        self.root(t).clone()
    }

    // Are these the same type, and such a simple one that there is nothing more to say of it: `usize`, or `&mut Dog`?
    pub fn is_plainly(&self, a: &Ty, b: &Ty) -> bool {
        match (self.root(a), self.root(b)) {
            (Ty::Con(n, xs), Ty::Con(m, ys)) => xs.is_empty() && ys.is_empty() && n == m,
            (Ty::Ref(x), Ty::Ref(y)) | (Ty::RefMut(x), Ty::RefMut(y)) => self.is_plainly(x, y),
            _ => false,
        }
    }

    pub fn root<'a>(&'a self, t: &'a Ty) -> &'a Ty {
        let mut cur = t;
        // Only low programs have a "given" (see `some_fn`), and this is asked of everything: no guards here.
        while !self.low {
            match cur {
                Ty::Con(_, _) => return cur,
                Ty::Var(v) => match &self.bind[*v] {
                    Some(next) => cur = next,
                    None => return cur,
                },
                Ty::Tag(_, inner) => cur = inner,
                _ => return cur,
            }
        }
        loop {
            match cur {
                Ty::Var(v) => match &self.bind[*v] {
                    Some(next) => cur = next,
                    None => return cur,
                },
                Ty::Tag(_, inner) => cur = inner,
                Ty::Con(n, args) if n == "given" => {
                    let real = self.root(&args[1]);
                    if let Ty::Var(_) = real {
                        return cur;
                    }
                    cur = real;
                }
                _ => return cur,
            }
        }
    }

    // What a bound says about `F: Fn(A) -> R`, where programs can tell a function from a pointer to one: it is
    // some type that can be called like that, and the argument for it will say which. See `root`.
    pub(super) fn some_fn(&mut self, f: Ty) -> Ty {
        if !self.low {
            return f;
        }
        let real = self.fresh();
        Ty::Con("given".to_string(), vec![f, real])
    }

    // The same, but stopping at a tag.
    pub(super) fn tagged(&self, t: &Ty) -> Ty {
        self.stem(t).clone()
    }

    pub(super) fn stem<'a>(&'a self, t: &'a Ty) -> &'a Ty {
        let mut cur = t;
        while let Ty::Var(v) = cur {
            match &self.bind[*v] {
                Some(next) => cur = next,
                None => break,
            }
        }
        cur
    }

    // With everything known so far filled in, and all marks and tags where they were.
    pub(super) fn filled(&self, t: &Ty) -> Ty {
        with_parts(self.stem(t), &|x| self.filled(x))
    }

    pub fn bound_to(&self, v: usize) -> Option<Ty> {
        self.bind[v].clone()
    }

    // The type with everything inference found out filled in, ready to be matched on.
    pub fn full(&self, t: &Ty) -> Ty {
        // peel(&self.exact(t)), in one go: this is asked for more often than anything else.
        if matches!(t, Ty::Con(_, args) if args.is_empty()) {
            return t.clone();
        }
        let t = self.root(t);
        match t {
            Ty::Con(_, args) if args.is_empty() => t.clone(),
            Ty::Con(n, args) => match mark_of(n, args) {
                Mark::None => self.exact(t),
                Mark::Shared => con1(unshared(n), self.exact(&args[0])),
                _ if self.holds_boxes && (n == HELD || n == "Box" && self.is_kept(&args[0])) => con1(HELD, self.exact(&args[0])),
                _ => self.full(&args[0]),
            },
            Ty::Ref(x) => ref_to(self.full(x)),
            Ty::RefMut(x) => mut_to(self.lent(x)),
            _ => peel(&self.exact(t)), // what a projection comes to can be a Box
        }
    }

    // The same for what a `&mut` leads to, or would.
    pub fn lent(&self, t: &Ty) -> Ty {
        replaceable(self.full(t), || self.is_boxed(t))
    }

    fn is_boxed(&self, t: &Ty) -> bool {
        match self.root(t) {
            Ty::Con(n, args) => !args.is_empty() && !matches!(mark_of(n, args), Mark::None | Mark::Shared) && (n == "Box" || self.is_boxed(&args[0])),
            t @ Ty::Proj(_, _, _) => matches!(self.exact(t), Ty::Con(n, _) if n == "Box"),
            _ => false,
        }
    }

    // Does Ruby have this only by value, so that in a Box it is not an object that could have an address? Then the Box
    // is one, in programs that ask where such things are (`holds_boxes`).
    fn is_kept(&self, t: &Ty) -> bool {
        let t = self.bare(t);
        self.is_value(t) && !matches!(t, Ty::Fn(_, _) | Ty::Param(_) | Ty::Proj(_, _, _)) && !is_unit(t)
    }

    pub fn is_value(&self, t: &Ty) -> bool {
        match t {
            Ty::Con(n, args) => match mark_of(n, args) {
                Mark::None => match n.as_str() {
                    "bool" | "char" | "()" | "Rc" | "Weak" | "ThreadId" | "Thread" | "JoinHandle" | "Waker" | "*ptr" | "NonNull" => true,
                    "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "f32" | "f64" => true,
                    "Vec" | "String" | "str" | "tuple" | "Array" => false,
                    _ => self.enums.contains_key(n) || is_range(t) || crate::library::is_plain(n) || is_guard(n),
                },
                Mark::Shared => true,
                _ => n == HELD || n == "Box" && is_any(&args[0]) || self.is_value(&args[0]),
            },
            Ty::Tag(_, x) => self.is_value(x),
            _ => true, // `*r = &other` points r elsewhere
        }
    }

    // The same, but a Box or an Arc stays one, also behind references: `impl Name for &T` is about
    // another T for a `&Box<L>` than for a `&L`.
    pub fn full_own(&self, t: &Ty) -> Ty {
        keep_own(&self.exact(t))
    }

    // The same with its marks still on.
    pub fn exact(&self, t: &Ty) -> Ty {
        self.exactly(t, false)
    }

    // `inside` a struct, `Iter<&T, borrowed>` is an Iter<&T>: a struct is one type, whether or not its iterator is
    // known to own nothing.
    pub(super) fn exactly(&self, t: &Ty, inside: bool) -> Ty {
        if matches!(t, Ty::Con(_, args) if args.is_empty()) {
            return t.clone(); // most of them
        }
        let t = self.root(t);
        match t {
            Ty::Con(n, args) => {
                if args.is_empty() {
                    return t.clone();
                }
                if n == "given" {
                    return self.exactly(&args[0], inside);
                }
                if inside && n == "Iter" {
                    let item = self.exactly(&args[0], true);
                    // (Which iterator it is does make another type: see `iter_kinds`.)
                    return match args.get(2) {
                        Some(kind) => Ty::Con("Iter".to_string(), vec![item, unit(), self.exactly(kind, true)]),
                        None => con1("Iter", item),
                    };
                }
                let inside = inside || self.is_user(n);
                if self.holds_boxes && n == "Box" && self.is_kept(&args[0]) {
                    return con1(HELD, self.exactly(&args[0], inside));
                }
                Ty::Con(n.clone(), args.iter().map(|a| self.exactly(a, inside)).collect())
            }
            Ty::Var(v) => match self.kinds[*v] {
                'i' => con("i32"),
                'f' => con("f64"),
                _ if self.std_hashers.contains(v) => con("std::RandomState"),
                _ if self.nevers.contains_key(v) => if self.enums.contains_key(NEVER) { con(NEVER) } else { Ty::Param("!".to_string()) },
                _ => unit(),
            },
            Ty::Ref(inner) => ref_to(self.exactly(inner, inside)),
            Ty::RefMut(inner) => mut_to(self.exactly(inner, inside)),
            Ty::Fn(args, ret) => {
                Ty::Fn(args.iter().map(|a| self.exactly(a, inside)).collect(), Box::new(self.exactly(ret, inside)))
            }
            Ty::Proj(b, n, of) => {
                let b = self.exact(b);
                let of = of.as_ref().map(|t| self.exact(t));
                match self.project(&b, n, of.as_ref()) {
                    Some(t) => self.exactly(&t, inside),
                    None => unit(),
                }
            }
            other => other.clone(),
        }
    }

    // Replaces `_`, `!` and not-yet-solvable projections with fresh variables.
    pub(super) fn holes(&mut self, t: &Ty) -> Ty {
        match t {
            Ty::Con(n, args) => {
                if n == "_" {
                    return self.fresh();
                }
                let mut out = Vec::new();
                for a in args {
                    out.push(if *a == Ty::Param("!".to_string()) { self.never(true) } else { self.holes(a) });
                }
                Ty::Con(n.clone(), out)
            }
            Ty::Ref(inner) => ref_to(self.holes(inner)),
            Ty::RefMut(inner) => mut_to(self.holes(inner)),
            Ty::Fn(args, ret) => {
                let mut out = Vec::new();
                for a in args {
                    out.push(self.holes(a));
                }
                let r = self.holes(ret);
                Ty::Fn(out, Box::new(r))
            }
            Ty::Param(n) if n == "!" => self.never(false),
            Ty::Tag(n, x) => Ty::Tag(n.clone(), Box::new(self.holes(x))),
            Ty::Proj(b, name, of) => {
                let b = self.holes(b);
                let of = match of {
                    Some(t) => Some(Box::new(self.holes(t))),
                    None => None,
                };
                match self.projection(b, name, of) {
                    Ty::Proj(b, name, of) => {
                        let v = self.fresh();
                        self.pending.push(Pending::Assoc(*b, name, of, v.clone()));
                        v
                    }
                    t => self.holes(&t),
                }
            }
            other => other.clone(),
        }
    }

    pub(super) fn occurs(&self, v: usize, t: &Ty) -> bool {
        match self.bare(t) {
            Ty::Var(w) => v == *w,
            Ty::Con(_, args) => args.iter().any(|a| self.occurs(v, a)),
            Ty::Ref(inner) | Ty::RefMut(inner) | Ty::Proj(inner, _, _) | Ty::Tag(_, inner) => self.occurs(v, inner),
            Ty::Fn(args, ret) => args.iter().any(|a| self.occurs(v, a)) || self.occurs(v, ret),
            Ty::Param(_) => false,
        }
    }

    pub(super) fn same_gat(&mut self, a: &Ty, b: &Ty) {
        let (Ty::Tag(n, _), Ty::Tag(m, _)) = (a, b) else { return };
        if n == m || !n.starts_with("gat~") || !m.starts_with("gat~") {
            return;
        }
        let find = |tag: &String| self.gats.borrow().get(&tag[4..].parse::<usize>().unwrap()).cloned();
        let (Some(x), Some(y)) = (find(n), find(m)) else { return };
        if x.0 == y.0 {
            for (a, b) in x.1.iter().zip(&y.1) {
                self.unify(a, b);
            }
        }
    }

    pub(super) fn bind_var(&mut self, v: usize, t: &Ty) {
        if self.occurs(v, t) || !self.nevers.is_empty() && self.nevers.get(&v) == Some(&true) && !is_con(t, NEVER) {
            return;
        }
        if self.fine {
            if let Ty::Con(n, x) = t {
                if n == "of~" {
                    return self.unify(&Ty::Var(v), &x[0]); // what else that says is about the function
                }
            }
        }
        if self.low {
            if let Ty::Con(n, args) = t {
                if n == "closure" && args.len() == 1 {
                    // From an `F: Fn()`: some closure, and which one is for whoever passes it to say.
                    let t = Ty::Con(n.clone(), vec![args[0].clone(), self.fresh()]);
                    return self.bind_var(v, &t);
                }
            }
        }
        if self.kinds[v] != 'a' {
            match &self.shallow(t) {
                Ty::Ref(inner) | Ty::RefMut(inner) => {
                    self.unify(&Ty::Var(v), inner);
                    return;
                }
                Ty::Con(n, args) => {
                    if let Some(tr) = n.strip_prefix("dyn ") {
                        if self.own_trait(tr) {
                            // `&22` as a `&dyn Shape`: which number that is depends on who is a Shape.
                            let args = args.iter().filter(|a| !is_binding(a)).cloned().collect();
                            self.pending.push(Pending::Bound(Ty::Var(v), Ty::Con(tr.to_string(), args)));
                        }
                    }
                    if !is_int(n) && !is_float(n) {
                        return;
                    }
                    // `map.get(&1)`, where the keys are Boxes: the 1 itself is none, and has no impl of theirs.
                    if let Some(inner) = unmark(self.root(t)) {
                        return self.unify(&Ty::Var(v), &inner);
                    }
                }
                _ => return,
            }
        }
        // `<[_; 8] as Array>::Item`, from the Target of some Deref: what that is may show later.
        let settled = if has_proj(t) { self.holes(t) } else { t.clone() };
        if self.bind[v].is_none() && settled != Ty::Var(v) {
            self.bind[v] = Some(settled);
        }
        self.forget_open();
    }

    pub(super) fn forget_open(&self) {
        if !self.projected_so_far.borrow().is_empty() {
            self.projected_so_far.borrow_mut().clear();
        }
        if !self.proved_so_far.borrow().is_empty() {
            self.proved_so_far.borrow_mut().clear();
        }
    }

    // Is `*p` as far from what is pointed at as `q` is? Then `&mut p` only stands for `p`, a pointer. With `*mut *mut i32`
    // wanted, `&mut end` is a pointer to `end`, even if nobody knows yet what `end` points to.
    fn same_depth(&self, p: &Ty, q: &Ty) -> bool {
        match self.raw(p) {
            Ty::Con(n, to) if n == "*ptr" => !is_mark(&self.raw(q), "*ptr") || is_mark(&self.raw(&to[0]), "*ptr"),
            _ => false,
        }
    }

    // `let r: &dyn Shape = &x;`, where nobody knows yet what x is: something that has a size, and not a `dyn Shape`. So that waits. (rustc's
    // coerce_unsized does the same for a type that has to be Sized. Of any other it says that it is the trait object: `unsized_vars` are such,
    // and `settle_object` finds the rest.)
    pub(super) fn unify_as(&mut self, want: &Ty, have: &Ty) {
        // (An `Iter` that is wanted itself is anything that can be iterated over; one behind something is a `dyn Iterator`.)
        let vague = matches!(self.root(want), Ty::Con(n, _) if n == "Iter" || n == "Future");
        self.as_object = !vague;
        self.unify(want, have);
        self.as_object = false;
    }

    fn waits_as(&self, v: usize, t: &Ty) -> bool {
        self.kinds[v] == 'a' && self.is_unsized_object(t) && !self.unsized_vars.iter().any(|x| matches!(self.root(x), Ty::Var(x) if *x == v))
    }

    fn is_unsized_object(&self, t: &Ty) -> bool {
        match self.root(t) {
            Ty::Con(n, args) if n == "also" || mark_of(n, args) == Mark::Quiet => self.is_unsized_object(&args[0]),
            Ty::Con(n, _) => n.starts_with("dyn ") || n == "Iter" || n == "Future" || n == "dynfn", // (which only some programs tell from another function)
            _ => false,
        }
    }

    // rustc has already accepted the program, so a mismatch here is a coercion, never a user
    // error. Learn what we can and move on.
    pub fn unify(&mut self, a: &Ty, b: &Ty) {
        // Mostly it is an i32 and an i32, and nothing needs a copy to see that. Nor do two references, for which only what is behind them counts.
        if self.gats.borrow().is_empty() {
            let (x, y) = (self.root(a), self.root(b));
            let behind = if let Ty::Con(n, xs) = x {
                if xs.is_empty() && matches!(y, Ty::Con(m, ys) if n == m && ys.is_empty()) {
                    return;
                }
                None
            } else if let (Ty::Ref(p), Ty::Ref(q)) | (Ty::RefMut(p), Ty::RefMut(q)) = (x, y) {
                Some((p.clone(), q.clone()))
            } else {
                None
            };
            if let Some((p, q)) = behind {
                return self.unify(&p, &q);
            }
        }
        let (ta, tb) = (self.tagged(a), self.tagged(b));
        self.same_gat(&ta, &tb);
        let a = self.raw(&ta);
        let b = self.raw(&tb);
        match (&a, &b) {
            (Ty::Var(x), Ty::Var(y)) => {
                if x != y {
                    // (What an `impl Shape` is may not be known yet. That it is one stays known.)
                    let to_x = self.kinds[*x] != 'a' || self.kinds[*y] == 'a' && matches!(ta, Ty::Tag(_, _)) && matches!(tb, Ty::Var(_));
                    let (from, to, t) = if to_x { (*y, *x, ta.clone()) } else { (*x, *y, tb.clone()) };
                    self.bind[from] = Some(t);
                    self.forget_open();
                    if !self.nevers.is_empty() {
                        if let Some(only) = self.nevers.get(&from).copied() {
                            self.nevers.insert(to, only);
                        }
                    }
                    if self.std_hashers.contains(&from) {
                        self.std_hashers.insert(to);
                    }
                    if let (Some(tag), false) = (self.opaque.get(&from).cloned(), self.opaque.contains_key(&to)) {
                        self.opaque.insert(to, tag);
                    }
                }
            }
            (Ty::Var(x), _) => self.bind_var(*x, &tb),
            (_, Ty::Var(y)) => {
                if self.as_object && self.waits_as(*y, &ta) { self.objects.push((*y, ta)) } else { self.bind_var(*y, &ta) }
            }
            _ if unmark(&a).is_some() || unmark(&b).is_some() => {
                match (&a, &b) {
                    (Ty::Con(n, xs), Ty::Con(m, ys)) if n == m => {
                        // One of several functions: that is a pointer, whatever its type says from here on.
                        if n == "fnitem" && xs.len() > 1 && ys.len() > 1 && show(&xs[1]) != show(&ys[1]) {
                            self.mixed_fns.push(con_name(&xs[1]));
                            self.mixed_fns.push(con_name(&ys[1]));
                        }
                        if n == "given" {
                            self.unify(&xs[1], &ys[1]);
                        }
                        if n == "closure" && xs.len() == 2 && ys.len() == 2 {
                            let (x, y) = (self.shallow(&xs[1]), self.shallow(&ys[1]));
                            if let (Ty::Con(x, _), Ty::Con(y, _)) = (&x, &y) {
                                if x != y && x != "?" && y != "?" {
                                    // They have become pointers.
                                    self.closure_parts.insert(x.clone(), Err("a closure".to_string()));
                                    self.closure_parts.insert(y.clone(), Err("a closure".to_string()));
                                }
                            } else {
                                self.unify(&x, &y);
                            }
                        }
                        if let (Some(x), Some(y)) = (xs.first(), ys.first()) {
                            self.unify(x, y); // (`impl Pin` in std.rsi says nothing of what is in it.)
                        }
                    }
                    (Ty::Con(n, xs), Ty::Con(m, ys)) if self.holds_boxes && (n == HELD || m == HELD) && key_of(&a) == key_of(&b) => self.unify(&xs[0], &ys[0]),
                    (Ty::Con(n, xs), other) | (other, Ty::Con(n, xs)) if n == "given" => {
                        self.unify(&xs[1], other);
                        let other = if self.fine { self.by_call_once(other, xs.len() > 2) } else { other.clone() };
                        self.unify(&xs[0], &other);
                    }
                    // `Box::new(AssertUnwindSafe(3))` as a `Box<dyn Any>`: that is made from all of it.
                    (m, o) | (o, m) if (is_mark(m, "AssertUnwindSafe") || is_mark(m, "SyncView")) && is_dyn(o) => {}
                    _ => self.unify(&unmark(&a).unwrap_or(a.clone()), &unmark(&b).unwrap_or(b.clone())),
                }
            }
            // Iterating over a borrowed collection yields borrows.
            (Ty::Con(n, xs), Ty::Ref(_) | Ty::RefMut(_)) if n == "Iter" && self.item_of(&b).is_some() => {
                if let Some(item) = self.item_of(&b) {
                    self.unify(&xs[0], &item);
                }
            }
            (Ty::Ref(p), Ty::Ref(q)) | (Ty::RefMut(p), Ty::RefMut(q)) => self.unify(p, q),
            (Ty::Ref(p), Ty::RefMut(q)) | (Ty::RefMut(p), Ty::Ref(q)) => self.unify(p, q),
            // `&mut x` where a raw pointer is wanted.
            (Ty::Ref(p) | Ty::RefMut(p), Ty::Con(n, q)) | (Ty::Con(n, q), Ty::Ref(p) | Ty::RefMut(p)) if n == "*ptr" && !self.same_depth(p, &q[0]) => {
                if self.as_object { self.unify(&q[0], p) } else { self.unify(p, &q[0]) }
            }
            // `&mut list` where anything iterable will do: that goes over `&mut` items.
            (Ty::Con(n, xs), Ty::Ref(q) | Ty::RefMut(q)) if n == "Iter" && !is_con(&self.raw(q), "Iter") && self.item_of(&b).is_some() => {
                let item = self.item_of(&b).unwrap();
                self.unify(&xs[0], &item);
            }
            (Ty::Ref(p), _) | (Ty::RefMut(p), _) => self.unify(p, &b),
            (_, Ty::Ref(q)) | (_, Ty::RefMut(q)) => self.unify(&a, q),
            (Ty::Fn(ps, r), Ty::Fn(qs, s)) => {
                for (p, q) in ps.iter().zip(qs) {
                    self.unify(p, q);
                }
                self.unify(r, s);
            }
            (Ty::Con(n, xs), Ty::Con(m, ys)) => {
                let list = |x: &str| x == "Vec" || x == "Array" || x == "VecDeque" || x == "LinkedList";
                let seq = list(n) && list(m);
                if n == m || seq || cuts(&a) && cuts(&b) && !is_bounds(&a) && !is_bounds(&b) {
                    for (x, y) in xs.iter().zip(ys) {
                        self.unify(x, y);
                    }
                    if xs.len() != ys.len() && (n == "HashMap" || n == "HashSet") {
                        // A type that names no hasher has std's, unless something else says more.
                        let last = if xs.len() > ys.len() { xs.last() } else { ys.last() };
                        if let Ty::Var(v) = self.raw(last.unwrap()) {
                            self.std_hashers.insert(v);
                        }
                    }
                } else if n == "Iter" {
                    if let Some(item) = self.item_of(&b) {
                        self.unify(&xs[0], &item);
                    }
                    self.has_as(&b, "Iterator");
                } else if n == "Future" {
                    if let Some(out) = self.project(&b, "Output", None) {
                        self.unify(&xs[0], &out);
                    }
                    self.has_as(&b, "Future");
                } else if self.assumed > 0 && (is_int(n) && is_int(m) || is_float(n) && is_float(m)) {
                    die(self.assumed, &format!("cannot tell yet that this number is of type `{}` or `{}`; add an annotation", n, m));
                } else if crate::types::any_memory() && [n, m].iter().any(|n| *n == "std::VecIn" || *n == "std::BoxIn") && !is_slice(&a) && !is_slice(&b) {
                    die(0, "a Vec or Box of std's allocator goes to what works with any, in a program that has one of its own: that is not supported");
                } else {
                    // `Box::new(vec![])` as a `Box<dyn Sink>`: the impl says what is in the list.
                    for (object, of, args) in [(n, &b, xs), (m, &a, ys)] {
                        let Some(tr) = object.strip_prefix("dyn ") else { continue };
                        let bindings: Vec<Ty> = args.iter().filter(|a| is_binding(a)).cloned().collect();
                        let args: Vec<Ty> = args.iter().filter(|a| !is_binding(a)).cloned().collect();
                        let open = has_var(&self.resolved(of)) || args.iter().any(|a| has_var(&self.resolved(a)));
                        if self.own_trait(tr) && open && !is_dyn(&self.raw(of)) && !is_own(&self.raw(of)) {
                            // `inner.map_future(|f| Box::pin(f) as _)` as a `dyn Service<R, Future = BoxFuture>`
                            for b in &bindings {
                                let name = con_name(b)[1..].to_string();
                                if let Some(by) = self.who_declares(tr, &args, &name) {
                                    self.pending.push(Pending::Assoc(of.clone(), name, Some(Box::new(by)), payload(b)[0].clone()));
                                }
                            }
                        }
                        if (self.own_trait(tr) || moves_bytes(tr)) && open && !is_dyn(&self.raw(of)) && !is_own(&self.raw(of)) {
                            self.pending.push(Pending::Bound(of.clone(), Ty::Con(tr.to_string(), args)));
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
