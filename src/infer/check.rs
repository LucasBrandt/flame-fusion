// Blocks, patterns, and expressions of which the type is known before they are looked at.
use super::*;

impl Cx {
    pub(super) fn block(&mut self, b: &Block, want: Option<Ty>) -> Ty {
        let mark = self.locals.len();
        for s in &b.stmts {
            match s {
                Stmt::Let(pat, ty, init, els) => {
                    let t = match ty {
                        Some(t) => {
                            let low = self.lower(t);
                            self.holes(&low)
                        }
                        None => self.fresh(),
                    };
                    if let Some(e) = init {
                        if ty.is_some() { self.check(e, &t) } else {
                            let got = self.infer(e);
                            self.unify(&t, &got);
                        }
                    }
                    if let Some(b) = els {
                        self.block(b, None);
                    }
                    self.bind_pat(pat, &t, RefKind::Move);
                }
                Stmt::Expr(e) => {
                    self.infer(e);
                }
            }
            if !self.pending.is_empty() {
                self.solve_pending();
                self.assume_iters();
            }
        }
        let t = match &b.tail {
            Some(e) => match want {
                Some(w) => {
                    self.check(e, &w);
                    self.types[e.id].clone()
                }
                None => self.infer(e),
            },
            None => if self.diverges(b) { self.never(false) } else { unit() },
        };
        self.locals.truncate(mark);
        t
    }

    pub fn diverges(&self, b: &Block) -> bool {
        if let Some(t) = &b.tail {
            return self.expr_diverges(t);
        }
        match b.stmts.last() {
            Some(Stmt::Expr(e)) => self.expr_diverges(e),
            Some(Stmt::Let(_, _, Some(e), None)) => self.expr_diverges(e),
            _ => false,
        }
    }

    pub fn expr_diverges(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Str(_) | ExprKind::Binary(_, _, _) => false, // most of them
            ExprKind::Return(_) | ExprKind::Break(_, _) | ExprKind::Continue(_) => true,
            ExprKind::Macro(name, _) => ["panic", "unreachable", "todo", "unimplemented"].contains(&name.as_str()),
            ExprKind::Call(f, _) => match self.calls.get(&f.id) {
                Some(c) => self.sigs[c.sig].never,
                None => false,
            },
            ExprKind::Method(_, _, _, _) => self.res.get(&e.id).map(|r| self.sigs[r.callee.sig].never).unwrap_or(false),
            ExprKind::Block(b) => self.diverges(b),
            ExprKind::If(_, a, Some(b)) => self.diverges(a) && self.expr_diverges(b),
            ExprKind::Match(_, arms) => !arms.is_empty() && arms.iter().all(|a| self.expr_diverges(&a.body)),
            ExprKind::Loop(label, b) => {
                let mut breaks = false;
                walk_block(b, &mut |x| {
                    if let ExprKind::Break(l, _) = &x.kind {
                        breaks = breaks || l.is_empty() || l == label;
                    }
                });
                !breaks
            }
            _ => false,
        }
    }

    pub(super) fn bind_pat(&mut self, p: &Pat, ty: &Ty, mode: RefKind) {
        let mut t = self.shallow(ty);
        let mut mode = mode;
        match &p.kind {
            PatKind::Bind(name, is_mut, kind, sub) => {
                if let Some(s) = sub {
                    self.bind_pat(s, &t, mode);
                }
                // Below a reference, `mut x` is a copy, not a reference to it.
                let by = if *kind == RefKind::Move && !*is_mut { mode } else { *kind };
                t = self.tagged(ty);
                match by {
                    RefKind::Move => {}
                    RefKind::Ref => {
                        self.ref_binds.insert(p.id, by);
                        t = ref_to(t);
                    }
                    RefKind::Mut => {
                        self.ref_binds.insert(p.id, by);
                        t = mut_to(t);
                    }
                }
                self.types[p.id] = t.clone();
                self.locals.push(Local { name: name.clone(), at: p.id, ty: t });
                return;
            }
            PatKind::Ref(inner) => {
                let x = match &t {
                    Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                    Ty::Var(_) => {
                        let v = self.fresh();
                        self.unify(&t, &ref_to(v.clone()));
                        v
                    }
                    other => other.clone(),
                };
                self.types[p.id] = t;
                return self.bind_pat(inner, &x, RefKind::Move);
            }
            PatKind::Wild | PatKind::Rest => {
                // Part of something borrowed is borrowed, and not for `_` to drop.
                self.types[p.id] = match mode {
                    RefKind::Move => t,
                    RefKind::Ref => ref_to(t),
                    RefKind::Mut => mut_to(t),
                };
                return;
            }
            PatKind::Or(alts) => {
                self.types[p.id] = t.clone();
                let mark = self.locals.len();
                let mut first = mark;
                for (i, a) in alts.iter().enumerate() {
                    self.bind_pat(a, &t, mode);
                    if i == 0 {
                        first = self.locals.len();
                        continue;
                    }
                    // They all bind the same names, to the same types.
                    for other in self.locals.split_off(first) {
                        let same = self.locals[mark..].iter().find(|l| l.name == other.name).map(|l| l.ty.clone());
                        if let Some(t) = same {
                            self.unify(&t, &other.ty);
                        }
                    }
                }
                return;
            }
            _ if self.is_mut(&t) => {
                self.behind_mut.insert(p.id);
            }
            _ if self.low && matches!(self.shallow(&t), Ty::Ref(_)) => {
                self.behind_ref.insert(p.id);
            }
            _ => {}
        }
        loop {
            let next = match &t {
                Ty::Ref(inner) => {
                    mode = RefKind::Ref;
                    self.shallow(inner)
                }
                Ty::RefMut(inner) => {
                    if mode != RefKind::Ref {
                        mode = RefKind::Mut;
                    }
                    self.shallow(inner)
                }
                _ => break,
            };
            t = next;
        }
        if mode == RefKind::Move {
            self.lent.remove(&p.id);
        } else {
            self.lent.insert(p.id);
        }
        self.types[p.id] = t.clone();
        match &p.kind {
            PatKind::Tuple(items) => {
                if let Ty::Var(_) = &t {
                    let mut vars = Vec::new();
                    for _ in items {
                        vars.push(self.fresh());
                    }
                    let tup = if vars.is_empty() { unit() } else { tuple(vars) };
                    self.unify(&t, &tup);
                    t = tup;
                }
                if let Ty::Con(_, args) = &t {
                    self.bind_list(items, args, mode);
                }
            }
            PatKind::Slice(items) => {
                self.slices = true;
                let rest = items.iter().any(|i| match &i.kind {
                    PatKind::Rest => true,
                    PatKind::Bind(_, _, _, Some(sub)) => matches!(sub.kind, PatKind::Rest),
                    _ => false,
                });
                if !rest && matches!(self.shallow(&t), Ty::Var(_)) {
                    self.solve_pending();
                    if let Ty::Var(_) = self.shallow(&t) {
                        // `let [a, b] = list.try_into()?`: rustc would know about any slice by now.
                        let array = Ty::Con("Array".to_string(), vec![self.fresh(), con(&format!("#{}", items.len()))]);
                        self.unify(&t, &array);
                    }
                }
                if let (Ty::Con(n, a), false) = (strip(&self.shallow(&t)), rest) {
                    // `[a, b]` says how long the array is.
                    if n == "Array" && matches!(self.shallow(&a[1]), Ty::Var(_)) {
                        self.unify(&a[1], &con(&format!("#{}", items.len())));
                    }
                }
                if let (Ty::Var(_), false) = (strip(&self.shallow(&t)), rest) {
                    // `let [r, g, b] = rng.random();`: nothing but an array has to have three.
                    let elem = self.fresh();
                    self.unify(&t, &array_ty(elem, items.len(), false));
                }
                let elem = self.fresh();
                self.unify(&t, &con1("Vec", elem.clone()));
                for i in items {
                    if let PatKind::Bind(name, _, by, Some(sub)) = &i.kind {
                        if let PatKind::Rest = &sub.kind {
                            let size = match strip(&self.shallow(&t)) {
                                Ty::Con(n, a) if n == "Array" => con_name(&self.shallow(&a[1])).trim_start_matches('#').parse::<usize>().ok(),
                                _ => None,
                            };
                            let part = match size {
                                Some(size) => Ty::Con("Array".to_string(), vec![elem.clone(), con(&format!("#{}", size + 1 - items.len()))]),
                                None => slice_of(elem.clone()),
                            };
                            let whole = match if *by == RefKind::Move { mode } else { *by } {
                                RefKind::Mut => mut_to(part),
                                RefKind::Ref => ref_to(part),
                                RefKind::Move => part,
                            };
                            self.types[i.id] = whole.clone();
                            self.locals.push(Local { name: name.clone(), at: i.id, ty: whole });
                            continue;
                        }
                    }
                    self.bind_pat(i, &elem, mode);
                }
            }
            PatKind::TupleStruct(segs, items) => match self.ctor(segs) {
                Some(c) => {
                    self.pat_args(p, &c.ty);
                    self.unify(&t, &c.ty);
                    let tys: Vec<Ty> = c.fields.iter().map(|f| f.ty.clone()).collect();
                    self.bind_list(items, &tys, mode);
                }
                None => die(p.line, &format!("unknown pattern `{}`", segs.join("::"))),
            },
            PatKind::Struct(segs, fields) => match self.braces_ctor(segs, Some(&t)) {
                Some(c) => {
                    self.pat_args(p, &c.ty);
                    self.unify(&t, &c.ty);
                    for f in fields {
                        match c.fields.iter().find(|d| d.name == f.name) {
                            Some(d) => self.bind_pat(&f.pat, &d.ty, mode),
                            None => die(p.line, &format!("no field `{}`", f.name)),
                        }
                    }
                }
                None => die(p.line, &format!("unknown pattern `{}`", segs.join("::"))),
            },
            PatKind::Path(path) => {
                if let Some(c) = self.ctor(&path.canon) {
                    self.pat_args(p, &c.ty);
                    self.unify(&t, &c.ty);
                } else {
                    // A constant, which may be all that says what is matched here.
                    self.want = Some(t.clone());
                    let e = Expr { id: p.id, line: p.line, kind: ExprKind::Path(path.clone()) };
                    let u = self.infer(&e);
                    self.want = None;
                    self.unify(&t, &u);
                }
            }
            PatKind::Lit(e) => {
                let u = self.infer(e);
                self.unify(&t, &u);
            }
            PatKind::Range(lo, hi, _) => {
                for e in [lo, hi] {
                    if let Some(e) = e {
                        self.want = Some(t.clone());
                        let u = self.infer(e);
                        self.want = None;
                        self.unify(&t, &u);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn bind_list(&mut self, items: &Vec<Pat>, tys: &Vec<Ty>, mode: RefKind) {
        let mut i = 0;
        for (n, p) in items.iter().enumerate() {
            if let PatKind::Rest = &p.kind {
                i = tys.len() - (items.len() - n - 1);
                continue;
            }
            if i < tys.len() {
                self.bind_pat(p, &tys[i], mode);
            }
            i += 1;
        }
    }

    // `trait Handler: Fn(Request) -> Reply`: how to call a `dyn Handler`.
    pub(super) fn called_as(&self, t: &Ty) -> Option<Ty> {
        let Ty::Con(n, args) = t else { return None };
        let mut todo = vec![(n.strip_prefix("dyn ")?.to_string(), args.clone())];
        while let Some((name, args)) = todo.pop() {
            let def = self.traits.get(&name)?;
            let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
            if let Some(f) = def.supers.iter().map(|s| self.lower_in(s, &map)).map(|s| unmark(&s).unwrap_or(s)).find(|s| matches!(s, Ty::Fn(_, _))) {
                return Some(f);
            }
            for s in def.supers.iter().filter(|s| self.own_trait(&con_name(s))) {
                todo.push((con_name(s), payload(&self.lower_in(s, &map))));
            }
        }
        None
    }

    // The same for what an opaque type was promised to be.
    pub(super) fn promised_function(&mut self, t: &Ty) -> Option<Ty> {
        let on_it: Vec<Ty> = self.promises(&self.tag_of(t)?).into_iter().filter_map(|b| match b {
            Ty::Con(tr, args) if self.own_trait(&tr) => Some(Ty::Con(format!("dyn {}", tr), args)),
            _ => None,
        }).collect();
        let f = on_it.iter().find_map(|b| self.called_as(b))?;
        let f = subst(&f, &HashMap::from([("Self".to_string(), t.clone())]));
        Some(self.holes(&f))
    }

    // `fn run(h: impl Handler)`, where `trait Handler: Fn(Request) -> Reply`: what a closure for it is given.
    fn function_of_bounds(&mut self, t: &Ty) -> Option<Ty> {
        let on_it: Vec<Ty> = self.pending.iter().filter_map(|p| match p {
            Pending::Bound(of, Ty::Con(tr, args)) if self.shallow(of) == *t && self.own_trait(tr) => Some(Ty::Con(format!("dyn {}", tr), args.clone())),
            _ => None,
        }).collect();
        let f = on_it.iter().find_map(|b| self.called_as(b))?;
        // `Fn(i32) -> Self::Out`
        let map = HashMap::from([("Self".to_string(), t.clone())]);
        let f = subst(&f, &map);
        Some(self.holes(&f))
    }

    // A closure where a `dyn Parser<T>` is wanted, or an `impl Parser<T>`: with `impl<T, F: Fn(&str) -> Option<T>> Parser<T> for F`
    // it can only be one like that.
    pub(super) fn function_for(&mut self, object: &Ty) -> Option<Ty> {
        let Ty::Con(n, args) = object else { return None };
        let tr = n.strip_prefix("dyn ")?;
        let for_all: Vec<ImplInfo> = self.impls.get(tr)?.iter().filter(|i| i.user && matches!(i.self_ty, Ty::Param(_))).cloned().collect();
        let [only] = for_all.as_slice() else { return None };
        let mut map = HashMap::new();
        for g in &only.bounds {
            let v = self.fresh();
            map.insert(g.name.clone(), v);
        }
        let of = only.self_ty.clone();
        let f = bounds_in(&only.bounds).into_iter().find(|(t, b)| *t == of && matches!(peel(b), Ty::Fn(_, _)))?.1;
        for (h, w) in only.args.iter().zip(args) {
            let h = subst(h, &map);
            let h = self.holes(&h);
            self.unify(&h, w);
        }
        let f = subst(&peel(&f), &map);
        Some(self.holes(&f))
    }

    // Is this what is wanted already, whatever is still open there?
    fn is_as_wanted(&self, have: &Ty, want: &Ty) -> bool {
        match (self.raw(have), self.raw(want)) {
            (_, Ty::Var(v)) => self.kinds[v] == 'a',
            (Ty::Con(n, a), Ty::Con(m, b)) => n == m && a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| self.is_as_wanted(x, y)),
            (Ty::Ref(a), Ty::Ref(b)) | (Ty::RefMut(a), Ty::RefMut(b)) => self.is_as_wanted(&a, &b),
            _ => false,
        }
    }

    // A `dyn Shape` itself, not in a Box or behind something.
    pub(super) fn is_object(&self, t: &Ty) -> bool {
        matches!(self.root(t), Ty::Con(n, _) if n.starts_with("dyn "))
    }

    // `T::Out`, of which nobody knows yet what it is?
    pub(super) fn is_open_assoc(&self, t: &Ty) -> bool {
        let t = self.shallow(t);
        matches!(t, Ty::Var(_)) && self.pending.iter().any(|p| matches!(p, Pending::Assoc(_, _, _, out) if self.shallow(out) == t))
    }

    pub fn check(&mut self, e: &Expr, want: &Ty) {
        self.expect.insert(e.id, want.clone());
        if self.done.remove(&e.id) {
            // Going through it again would take twice as long for each call around it.
            let have = self.types[e.id].clone();
            if self.is_as_wanted(&have, want) {
                self.unify_as(want, &have);
                return;
            }
        }
        match &e.kind {
            ExprKind::Closure(params, body, _) => {
                let w = self.shallow(&strip(&self.shallow(want)));
                let w = if is_con(&w, "Rc") { self.deref_step(&w).unwrap() } else { w };
                let w = self.function_for(&w).or_else(|| self.called_as(&self.shallow(&w))).unwrap_or(w);
                let w = if matches!(w, Ty::Var(_)) { self.function_of_bounds(&w).unwrap_or(w) } else { w };
                let w = match (&w, &body.kind) {
                    (Ty::Fn(ps, _), ExprKind::Async(_, Takes::Params)) if self.fine => Ty::Fn(ps.clone(), Box::new(self.fresh())), // see `by_call_once`
                    _ => w,
                };
                let t = self.closure(params, body, &w);
                let t = self.closure_type(e.id, t);
                self.types[e.id] = t.clone();
                self.direct = true;
                self.unify_as(want, &t);
                self.direct = false;
            }
            ExprKind::Call(f, args) if args.len() == 1 && self.is_box_new(f) => {
                let whole = self.raw(want);
                let inside = match if is_mark(&whole, "Pin") { self.raw(&peel_one(&whole)) } else { whole } {
                    Ty::Con(n, x) if n == "Box" => x[0].clone(),
                    Ty::Var(_) => self.fresh(),
                    other => other,
                };
                if is_slice(&self.shallow(&inside)) && matches!(&f.kind, ExprKind::Path(p) if p.segs[p.segs.len() - 1] == "from") {
                    // Box<[u8]> from a Box<str>: its bytes.
                    let t = self.infer(&args[0]);
                    if ["str", "String"].contains(&con_name(&strip(&self.shallow(&t))).as_str()) {
                        self.types[e.id] = want.clone();
                        return;
                    }
                    if is_borrow(&self.shallow(&t)) {
                        let have = self.item_of(&strip(&self.shallow(&t))).unwrap_or(unit());
                        let item = self.item_of(&self.shallow(&inside)).unwrap_or(unit());
                        self.unify(&item, &have);
                        self.types[e.id] = want.clone();
                        return;
                    }
                }
                self.check(&args[0], &inside);
                // For a `Box<Box<dyn Shape>>` or a `Box<&dyn Shape>`, it is the inner one that becomes a trait object, with all there is in it.
                let object = match self.raw(&inside) {
                    Ty::Con(n, x) if n == "Box" || n == "Rc" => con_name(&self.raw(&x[0])).starts_with("dyn "),
                    Ty::Ref(x) | Ty::RefMut(x) => con_name(&self.raw(&x)).starts_with("dyn "),
                    _ => false,
                };
                let t = if object { inside } else { self.types[args[0].id].clone() };
                let t = self.boxed_ty(f, t);
                self.expect.insert(args[0].id, unboxed_once(&t));
                self.types[e.id] = t.clone();
                self.unify_as(want, &t);
            }
            // In `Box::new({ let a = A; a })` it is the Box that makes a trait object of it, once. (A closure wants to know what it is for.)
            ExprKind::Block(_) | ExprKind::If(_, _, _) | ExprKind::Match(_, _) if self.is_object(want) && !ends_in_closure(e) => {
                let t = self.infer(e);
                self.types[e.id] = t.clone();
                if !self.is_open_assoc(&t) {
                    self.unify_as(want, &t);
                }
            }
            ExprKind::Block(b) => {
                let t = self.block(b, Some(want.clone()));
                self.types[e.id] = t.clone();
                self.unify_as(want, &t);
            }
            // Any iterator will do, but it has to be the same type in every branch.
            ExprKind::If(_, _, _) | ExprKind::Match(_, _) if is_con(&self.shallow(want), "Iter") => {
                let t = self.branches(e, None);
                self.types[e.id] = t.clone();
                self.unify_as(want, &t);
            }
            ExprKind::If(_, _, _) | ExprKind::Match(_, _) => {
                let t = self.branches(e, Some(want.clone()));
                self.types[e.id] = t;
            }
            ExprKind::Tuple(items) if !items.is_empty() => {
                if let Ty::Con(n, args) = self.shallow(want) {
                    if n == "tuple" && args.len() == items.len() {
                        for (i, w) in items.iter().zip(&args) {
                            self.check(i, w);
                        }
                        self.types[e.id] = tuple(items.iter().map(|i| self.types[i.id].clone()).collect());
                        return;
                    }
                }
                let t = self.infer(e);
                self.unify_as(want, &t);
            }
            ExprKind::Array(items, is_vec) => {
                let v = match self.shallow(&strip(&self.shallow(want))) {
                    Ty::Con(n, args) if (n == "Vec" || n == "Array") && !args.is_empty() => args[0].clone(),
                    _ => self.fresh(),
                };
                for i in items {
                    self.check(i, &v);
                }
                let t = array_ty(v, items.len(), *is_vec);
                self.types[e.id] = t.clone();
                self.unify_as(want, &t);
            }
            ExprKind::Ref(is_mut, inner) => {
                let w = match self.shallow(want) {
                    Ty::Ref(x) | Ty::RefMut(x) => self.shallow(&x),
                    Ty::Con(n, x) if n == "*ptr" => self.shallow(&x[0]),
                    Ty::Var(_) => {
                        // `first(&[1, 2])`: the parameter is the reference, not the array.
                        let to = self.fresh();
                        let r = if *is_mut { mut_to(to.clone()) } else { ref_to(to.clone()) };
                        self.unify(want, &r);
                        to
                    }
                    other => other,
                };
                match &inner.kind {
                    ExprKind::Array(_, _) | ExprKind::Closure(_, _, _) => {
                        self.check(inner, &w);
                        self.expect.remove(&inner.id);
                        let t = self.types[inner.id].clone();
                        let t = if *is_mut { mut_to(t) } else { ref_to(t) };
                        self.types[e.id] = t.clone();
                    }
                    // `&mut Writer { out: &mut v }` where a `&mut Writer<&mut dyn Backend>` is wanted.
                    ExprKind::Struct(_, _, _) if matches!(&w, Ty::Con(n, args) if self.is_user(n) && args.iter().any(|a| con_name(&strip(&self.shallow(a))).starts_with("dyn "))) => {
                        self.check(inner, &w);
                        let t = self.types[inner.id].clone();
                        self.types[e.id] = if *is_mut { mut_to(t) } else { ref_to(t) };
                    }
                    _ => {
                        let t = self.infer(e);
                        let t = self.led_to(want, &t).unwrap_or(t);
                        self.unify_as(want, &t);
                    }
                }
            }
            _ => {
                let direct = match &e.kind {
                    ExprKind::Call(_, _) | ExprKind::Struct(_, _, _) | ExprKind::Path(_) => true,
                    ExprKind::Loop(_, _) | ExprKind::Labeled(_, _) => !self.is_object(want), // what each `break` in it becomes
                    ExprKind::Method(_, name, _, args) => ["into", "try_into"].contains(&name.as_str()) || args.is_empty() && ["as_ref", "as_mut", "borrow", "borrow_mut"].contains(&name.as_str()) || args.iter().any(|a| matches!(a.kind, ExprKind::Closure(_, _, _))),
                    _ => false,
                };
                // `Iter` stands for "anything iterable", so it says nothing about the value itself.
                // And nothing is a `dyn Shape` that is given for one: it becomes that in the Box.
                let object = self.is_object(want);
                let vague = is_con(self.bare(want), "Iter") || is_con(self.bare(want), "Future");
                if if vague { matches!(&e.kind, ExprKind::Method(_, name, _, _) if self.wrapped_by(want, name).is_some()) } else { direct } {
                    self.want = Some(want.clone());
                }
                let t = self.infer(e);
                self.want = None;
                if vague && matches!(self.shallow(&t), Ty::Var(_)) {
                    // `list.extend(more.into())`: a bound may know what comes out.
                    self.solve_pending();
                }
                if object && matches!(self.shallow(&t), Ty::Var(_)) {
                    self.solve_pending();
                    if self.is_open_assoc(&t) {
                        return;
                    }
                }
                let t = self.led_to(want, &t).unwrap_or(t);
                self.unify_as(want, &t);
            }
        }
    }

    // `&Arc<Mutex<X>>` where a `&Mutex<T>` is wanted: what it derefs to says what T is.
    pub(super) fn led_to(&self, want: &Ty, have: &Ty) -> Option<Ty> {
        let (Ty::Ref(w) | Ty::RefMut(w), Ty::Ref(h) | Ty::RefMut(h)) = (self.bare(want), self.bare(have)) else { return None };
        if !matches!(self.bare(w), Ty::Con(name, args) if !args.is_empty() || self.is_user(name)) {
            return None;
        }
        let shared = |t: &Ty| is_arc(&self.raw(t));
        let (arc, other) = (shared(w), shared(w) != shared(h));
        let (w, mut h) = (self.shallow(w), self.shallow(h));
        let (Ty::Con(name, _), Ty::Con(_, _)) = (&w, &h) else { return None };
        if is_con(&h, name) {
            // An `&Rc<Arc<X>>` where an `&Arc<T>` is wanted.
            let inside = if name == "Rc" && other { payload(&h)[0].clone() } else { return None };
            return if is_con(&self.shallow(&inside), "Rc") && shared(&inside) == arc { Some(ref_to(inside)) } else { None };
        }
        while let Some(next) = self.deref_step(&h) {
            h = self.shallow(&next);
            if is_con(&h, name) {
                return Some(ref_to(h));
            }
        }
        None
    }

    // (`canon` and not `segs`: a program can have a Box or a Pin of its own.)
    pub(super) fn is_box_new(&self, f: &Expr) -> bool {
        match &f.kind {
            ExprKind::Path(p) => {
                let n = p.canon.len();
                let one_step = |last: &str| ["new", "pin"].contains(&last) || last == "from" && self.box_from(p).is_none();
                n > 1 && p.canon[n - 2] == "Box" && one_step(&p.canon[n - 1])
            }
            _ => false,
        }
    }

    // `Box::from`, next to an own `impl From<u8> for Box<Mine>`: it can be that one, or any of std's. `into` finds out which.
    pub fn box_from(&self, p: &Path) -> Option<Path> {
        let n = p.canon.len();
        if n < 2 || p.canon[n - 2] != "Box" || p.canon[n - 1] != "from" {
            return None;
        }
        self.box_from_into()
    }

    fn box_from_into(&self) -> Option<Path> {
        let std = |t: Option<&Ty>| t.is_some_and(|t| con_name(&strip(t)).starts_with("std::"));
        let own = |i: &ImplInfo| is_own(&i.self_ty) && !(std(Some(&i.self_ty)) && std(i.args.first())); // (`From<CString> for Box<CStr>`)
        if !self.impls.get("From").is_some_and(|l| l.iter().any(own)) {
            return None;
        }
        let names = vec!["Into".to_string(), "into".to_string()];
        Some(Path { segs: names.clone(), canon: names, gens: Vec::new(), owner_gens: Vec::new(), owner: None })
    }

    // `Box::leak` and friends, in programs that do not look at memory.
    pub(super) fn box_step(&self, p: &Path) -> Option<String> {
        let n = p.canon.len();
        if n < 2 {
            return None;
        }
        let known = !self.low && p.canon[n - 2] == "Box" && ["leak", "into_raw", "from_raw", "into_pin", "into_inner"].contains(&p.canon[n - 1].as_str());
        if known || (p.canon[n - 2] == "Pin" && p.canon[n - 1] == "new") { Some(format!("{}::{}", p.canon[n - 2], p.canon[n - 1])) } else { None }
    }

    pub(super) fn closure(&mut self, params: &Vec<ParamDef>, body: &Expr, want: &Ty) -> Ty {
        let mark = self.locals.len();
        let mut tys = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let mut t = match &p.ty {
                Some(t) => {
                    let low = self.lower(t);
                    self.holes(&low)
                }
                None => self.fresh(),
            };
            if let Ty::Fn(ws, _) = want {
                if i < ws.len() {
                    if p.ty.is_none() {
                        t = ws[i].clone();
                    } else {
                        self.unify(&t, &ws[i]);
                    }
                }
            }
            self.bind_pat(&p.pat, &t, RefKind::Move);
            tys.push(t);
        }
        let ret = match want {
            Ty::Fn(_, r) => result_of(r),
            _ => self.fresh(),
        };
        if let Some(t) = self.closure_rets.get(&body.id).cloned() {
            let low = self.lower(&t);
            let t = self.holes(&low);
            self.unify(&ret, &t);
        }
        self.rets.push(ret.clone());
        let loops = std::mem::take(&mut self.loops);
        if self.expr_diverges(body) {
            self.infer(body);
            self.is_never(&ret, false);
        } else {
            self.check(body, &ret);
        }
        self.loops = loops;
        self.rets.pop();
        self.locals.truncate(mark);
        Ty::Fn(tys, Box::new(ret))
    }

    // `if choice.into() {`: into a bool.
    pub(super) fn condition(&mut self, c: &Expr) {
        let t = self.infer(c);
        if let Ty::Var(_) = self.shallow(&t) {
            self.unify(&t, &con("bool"));
        }
    }

    // `match name { Some(x) => x, None => "none" }` with an `x: &Rc<str>`: a later branch that is what an earlier one
    // leads to makes that the type of them all.
    fn led_by_later(&mut self, out: &Ty, before: &[&Expr], later: &Expr) -> Option<Ty> {
        let (Ty::Ref(mut x), Ty::Ref(y)) = (self.raw(out), self.raw(&self.types[later.id])) else { return None };
        let to = self.raw(&y);
        if matches!(to, Ty::Var(_)) || con_name(&self.raw(&x)) == con_name(&to) {
            return None;
        }
        while con_name(&self.raw(&x)) != con_name(&to) {
            let of = self.raw(&x);
            x = Box::new(if is_con(&of, "String") && is_con(&to, "str") { to.clone() } else { self.deref_step(&of)? });
        }
        self.unify(&x, &to);
        let all = ref_to(to);
        for b in before.iter().copied().chain([later]) {
            self.expect_of_tails(b, &all);
        }
        Some(all)
    }

    // What is wanted of an expression is wanted of what it ends in.
    fn expect_of_tails(&mut self, e: &Expr, want: &Ty) {
        self.expect.insert(e.id, want.clone());
        match &e.kind {
            ExprKind::Block(b) => {
                self.types[e.id] = want.clone();
                if let Some(t) = &b.tail {
                    self.expect_of_tails(t, want);
                }
            }
            ExprKind::If(_, a, Some(b)) => {
                self.types[e.id] = want.clone();
                if let Some(t) = &a.tail {
                    self.expect_of_tails(t, want);
                }
                self.expect_of_tails(b, want);
            }
            ExprKind::Match(_, arms) => {
                self.types[e.id] = want.clone();
                for a in arms {
                    self.expect_of_tails(&a.body, want);
                }
            }
            _ => {}
        }
    }

    pub(super) fn branches(&mut self, e: &Expr, want: Option<Ty>) -> Ty {
        let open = want.is_none();
        let mut out = match want {
            Some(w) => w,
            None => self.fresh(),
        };
        match &e.kind {
            ExprKind::If(c, then, els) => {
                let mark = self.locals.len();
                self.condition(c);
                let t = self.block(then, Some(out.clone()));
                self.locals.truncate(mark);
                match els {
                    Some(b) => {
                        if !self.diverges(then) {
                            self.unify_as(&out, &t);
                        }
                        if self.expr_diverges(b) { self.infer(b); } else {
                            self.check(b, &out);
                            let before: Vec<&Expr> = then.tail.iter().map(|t| &**t).collect();
                            if let (true, Some(t)) = (open, self.led_by_later(&out, &before, b)) {
                                out = t;
                            }
                        }
                    }
                    None => {
                        self.unify(&out, &unit());
                        return unit();
                    }
                }
            }
            ExprKind::Match(subject, arms) => {
                let st = self.infer(subject);
                self.solve_pending();
                if arms.len() > 1 && !self.known(&strip(&st)) {
                    // All patterns come before all guards: a later one may say what it is.
                    let mark = self.locals.len();
                    for a in arms {
                        self.bind_pat(&a.pat, &st, RefKind::Move);
                    }
                    self.locals.truncate(mark);
                }
                for (n, a) in arms.iter().enumerate() {
                    let mark = self.locals.len();
                    self.bind_pat(&a.pat, &st, RefKind::Move);
                    if let Some(g) = &a.guard {
                        self.infer(g);
                    }
                    if self.expr_diverges(&a.body) { self.infer(&a.body); } else {
                        self.check(&a.body, &out);
                        let before: Vec<&Expr> = arms[..n].iter().map(|a| &a.body).collect();
                        if let (true, Some(t)) = (open, self.led_by_later(&out, &before, &a.body)) {
                            out = t;
                        }
                    }
                    self.locals.truncate(mark);
                }
            }
            _ => {}
        }
        let leaves = match &e.kind {
            ExprKind::If(_, then, els) => self.diverges(then) || els.as_ref().is_some_and(|b| self.expr_diverges(b)),
            ExprKind::Match(_, arms) => arms.iter().any(|a| self.expr_diverges(&a.body)),
            _ => false,
        };
        if leaves {
            self.is_never(&out, false); // if nothing else says what it is
        }
        out
    }
}

fn ends_in_closure(e: &Expr) -> bool {
    let tail = |b: &Block| b.tail.as_ref().is_some_and(|x| ends_in_closure(x));
    match &e.kind {
        ExprKind::Closure(_, _, _) => true,
        ExprKind::Block(b) => tail(b),
        ExprKind::If(_, b, els) => tail(b) || els.as_ref().is_some_and(|x| ends_in_closure(x)),
        ExprKind::Match(_, arms) => arms.iter().any(|a| ends_in_closure(&a.body)),
        _ => false,
    }
}
