// The types of expressions.
use super::*;

impl Cx {
    pub fn infer(&mut self, e: &Expr) -> Ty {
        let t = self.infer_kind(e);
        self.types[e.id] = t.clone();
        t
    }

    // For a name as macros write it, what it can mean: itself, what whoever defined that macro calls so,
    // and so on, each with the id from which on the macro does not see variables any more.
    // `let x = 1; macro_rules! m { () => { x } } let x = 2; m!()` is 1.
    pub fn meanings<'a>(&self, name: &'a str) -> Vec<(&'a str, usize)> {
        let mut out = vec![(name, usize::MAX)];
        let mut name = name;
        let mut limit = usize::MAX;
        while let Some(at) = name.rfind('#') {
            if at == 1 && is_raw(name) {
                break;
            }
            if let Some(since) = name[at + 1..].parse().ok().and_then(|m: usize| self.macro_since.get(&m)) {
                limit = limit.min(*since);
            }
            name = &name[..at];
            out.push((name, limit));
        }
        out
    }

    pub(super) fn local(&self, name: &str) -> Option<Ty> {
        self.local_at(name).map(|l| l.0)
    }

    // And the id of its pattern.
    pub(super) fn local_at(&self, name: &str) -> Option<(Ty, usize)> {
        if let Some(l) = self.locals.iter().rev().find(|l| l.name == name) {
            return Some((l.ty.clone(), l.at));
        }
        if !name.contains('#') {
            return None;
        }
        for (name, limit) in self.meanings(name) {
            if let Some(l) = self.locals.iter().rev().find(|l| l.name == name && l.at < limit) {
                if self.locals.iter().rev().find(|l| l.name == name).is_some_and(|newest| newest.at != l.at) {
                    self.held.borrow_mut().insert(name.to_string());
                }
                return Some((l.ty.clone(), l.at));
            }
        }
        None
    }

    pub(super) fn future_output(&mut self, t: &Ty, line: usize) -> Ty {
        self.solve_pending();
        let t = self.shallow(&strip(&self.shallow(t)));
        match self.project(&t, "Output", None) {
            Some(t) => t,
            None => die(line, "`.await` needs a future"),
        }
    }

    pub(super) fn infer_kind(&mut self, e: &Expr) -> Ty {
        let want = if self.want.is_some() { self.want.take() } else { None };
        match &e.kind {
            ExprKind::Path(_) if self.is_box_new(e) => {
                // `.map(Box::new)`
                let t = self.fresh();
                let boxed = self.boxed_ty(e, t.clone());
                let f = Ty::Fn(vec![t], Box::new(boxed));
                if self.low { con1("fnitem", f) } else { f }
            }
            ExprKind::Path(p) => {
                self.want = want;
                let outer = self.asked_at.replace(e.id);
                let t = match self.box_from(p) {
                    Some(there) => {
                        let (made, t) = (self.owner_ty(p), self.path(e, &there));
                        self.unsized_vars.extend(unmark(&made));
                        let f = if is_mark(&t, "fnitem") { peel_one(&t) } else { t.clone() };
                        if let Ty::Fn(_, r) = &f {
                            self.unify(r, &made);
                        }
                        t
                    }
                    None => self.path(e, p),
                };
                self.asked_at.set(outer);
                self.want = None;
                match &t {
                    Ty::Fn(ps, r) if self.iter_kinds => Ty::Fn(ps.clone(), Box::new(self.kind_by_path(e, ps.first(), *r.clone()))),
                    Ty::Con(n, of) if n == "fnitem" && self.iter_kinds => match &of[0] {
                        Ty::Fn(ps, r) => Ty::Con(n.clone(), [vec![Ty::Fn(ps.clone(), Box::new(self.kind_by_path(e, ps.first(), *r.clone())))], of[1..].to_vec()].concat()),
                        _ => t,
                    },
                    _ => t,
                }
            }
            ExprKind::Method(recv, name, gens, args) => {
                self.want = want;
                let t = self.method(e, recv, name, gens, args);
                self.want = None;
                t
            }
            ExprKind::Str(_) => ref_to(con("str")),
            ExprKind::Field(base, name) => {
                let t = self.infer(base);
                self.field(e, &t, name)
            }
            ExprKind::Binary(op, a, b) => {
                let t = self.binary(e, op, a, b);
                if self.given.is_empty() { t } else { self.promised_output(a, op_trait(op_method(op)), t) }
            }
            ExprKind::Ref(is_mut, inner) => {
                let t = self.infer(inner);
                let t = if *is_mut { mut_to(t) } else { ref_to(t) };
                if self.pinned.contains(&e.id) { con1("Pin", t) } else { t }
            }
            ExprKind::Call(f, args) => {
                self.want = want;
                let mut t = self.call(e, f, args);
                if self.iter_kinds {
                    let on = args.first().map(|a| self.types[a.id].clone());
                    t = self.kind_by_path(f, on.as_ref(), t);
                }
                if self.is_once(&self.types[f.id].clone()) {
                    self.once.insert(e.id);
                }
                self.want = None;
                t
            }
            ExprKind::Int(_, suffix) => if suffix.is_empty() { self.fresh_kind('i') } else { con(suffix) },
            ExprKind::Float(s) => ["f32", "f64"].iter().find(|n| s.ends_with(**n)).map(|n| con(n)).unwrap_or_else(|| self.fresh_kind('f')),
            ExprKind::Char(_) => con("char"),
            ExprKind::Bool(_) => con("bool"),
            ExprKind::Unary(op, inner) => {
                let t = self.unary(e, op, inner);
                if op == "*" || self.given.is_empty() { t } else { self.promised_output(inner, if op == "-" { "Neg" } else { "Not" }, t) }
            }
            ExprKind::Assign(op, a, b) => self.assign(e, op, a, b),
            ExprKind::Index(base, idx) => self.index(e, base, idx),
            ExprKind::Range(a, b, incl) => {
                let v = self.fresh();
                for x in [a, b] {
                    if let Some(x) = x {
                        let t = self.infer(x);
                        self.unify(&v, &t);
                    }
                }
                let name = range_type(a.is_some(), b.is_some(), *incl);
                if name == "RangeFull" { con(name) } else { con1(name, v) }
            }
            ExprKind::Cast(inner, t) => {
                self.renews = self.renews || is_mark(t, "*ptr") && matches!(inner.kind, ExprKind::Ref(_, _));
                let low = self.lower(t);
                let t = self.holes(&low);
                match &t {
                    Ty::Fn(_, _) | Ty::RefMut(_) | Ty::Ref(_) => self.check(inner, &t),
                    Ty::Con(n, _) if n.starts_with("dyn ") || n == "Rc" || n == "fnptr" || n == "std::BoxIn" || is_own(&t) => self.check(inner, &t),
                    Ty::Con(n, to) if n == "*ptr" => {
                        let from = self.infer(inner);
                        let mut same = false;
                        let from = match self.raw(&from) {
                            Ty::Ref(x) | Ty::RefMut(x) => {
                                same = true; // nothing but itself, without a second `as`
                                self.raw(&x)
                            }
                            Ty::Con(n, x) if n == "*ptr" => self.raw(&x[0]),
                            other => {
                                self.unify(&other, &con("usize"));
                                return t;
                            }
                        };
                        match (&from, self.raw(&to[0])) {
                            // `a = &*(p as *const _ as *const _)`: other uses say what `_` is, or it is the same as before.
                            (_, Ty::Var(_)) if !same => self.casts.push((from, to[0].clone())),
                            (_, Ty::Var(_)) | (Ty::Var(_), _) => self.unify_as(&to[0], &from),
                            _ => {}
                        }
                    }
                    _ => {
                        let from = self.infer(inner);
                        // `3_000_000_000 as i64` is an i64 from the start.
                        let mut x = &**inner;
                        while let ExprKind::Unary(op, y) = &x.kind {
                            if op == "*" {
                                break;
                            }
                            x = y;
                        }
                        if let (ExprKind::Int(_, _), Ty::Var(_), true) = (&x.kind, self.raw(&from), is_int(&con_name(&t))) {
                            self.unify(&from, &t);
                        }
                        if let Ty::Var(_) = &t {
                            self.expect.insert(inner.id, t.clone()); // `Box::new(x) as _`, which may turn out to be a `Box<dyn Tr>`
                        }
                        if let (Ty::Var(_), Ty::Fn(_, _)) = (&t, self.shallow(&from)) {
                            self.unify(&t, &from); // `.map(project as _)`
                        }
                    }
                }
                t
            }
            ExprKind::Try(inner) => {
                let t = self.infer(inner);
                self.solve_pending();
                let ret = self.rets.last().cloned().unwrap_or(unit());
                if !self.known(&t) {
                    // `|x| Ok(x? + 1)`: whoever calls it says what it is.
                    let out = self.never(false);
                    self.pending.push(Pending::Try(t, out.clone(), ret, e.line));
                    return out;
                }
                let out = self.tried(&t, &ret, e.line);
                self.is_never(&out, false); // the `return` in it says so, if nothing else says what it is
                out
            }
            ExprKind::If(_, _, _) | ExprKind::Match(_, _) => self.branches(e, None),
            ExprKind::Let(p, inner) => {
                let t = self.infer(inner);
                self.solve_pending();
                self.bind_pat(p, &t, RefKind::Move);
                con("bool")
            }
            ExprKind::Block(b) => self.block(b, None),
            ExprKind::Labeled(label, b) => {
                let v = want.clone().unwrap_or_else(|| self.fresh());
                self.loops.push((label.clone(), v.clone()));
                let t = self.block(b, want);
                self.loops.pop();
                if !self.diverges(b) {
                    self.unify_as(&v, &t);
                }
                v
            }
            ExprKind::Async(b, takes) => {
                if let Takes::Params = takes {
                    self.async_closures.insert(e.id);
                }
                let v = self.fresh();
                self.rets.push(v.clone());
                let loops = std::mem::take(&mut self.loops);
                let t = self.block(b, Some(v.clone()));
                self.loops = loops;
                self.rets.pop();
                self.unify(&v, &t);
                if self.fine { Ty::Con("Future".to_string(), vec![v, con(&format!("@c{}x{}", e.id, self.here))]) } else { con1("Future", v) }
            }
            ExprKind::Await(inner) => {
                let t = self.infer(inner);
                self.future_output(&t, e.line)
            }
            ExprKind::While(label, c, b) => {
                let mark = self.locals.len();
                self.condition(c);
                self.loops.push((label.clone(), unit()));
                self.block(b, None);
                self.loops.pop();
                self.locals.truncate(mark);
                unit()
            }
            ExprKind::Loop(label, b) => {
                let v = want.unwrap_or_else(|| self.fresh());
                self.loops.push((label.clone(), v.clone()));
                self.block(b, None);
                self.loops.pop();
                if self.expr_diverges(e) {
                    self.is_never(&v, false);
                }
                v
            }
            ExprKind::For(label, p, it, b) => {
                let t = self.infer(it);
                self.solve_pending();
                let open = if self.known(&t) { None } else { self.promised_item(&self.shallow(&t), "IntoIterator").or_else(|| self.promised_item(&self.shallow(&t), "Iterator")) };
                let item = match self.item_of(&t).or(open) {
                    Some(i) => i,
                    // `for x in &made`, and only further down is said what collect() has made.
                    None if !self.known(&strip(&t)) => {
                        let item = self.fresh();
                        self.looped.push((t.clone(), e.line));
                        self.pending.push(Pending::Item(t, item.clone()));
                        item
                    }
                    None => die(e.line, &format!("cannot iterate over `{}`", show(&self.full(&t)))),
                };
                // `&mut <[(usize, char); 9] as Array>::Item`
                let item = if has_proj(&item) { self.holes(&item) } else { item };
                let mark = self.locals.len();
                self.bind_pat(p, &item, RefKind::Move);
                self.loops.push((label.clone(), unit()));
                self.block(b, None);
                self.loops.pop();
                self.locals.truncate(mark);
                unit()
            }
            ExprKind::Break(label, v) => {
                if let Some(v) = v {
                    let found = self.loops.iter().rev().find(|l| label.is_empty() || l.0 == *label).cloned();
                    if let Some(l) = found {
                        self.check(v, &l.1);
                    }
                }
                self.never(false)
            }
            ExprKind::Continue(_) => self.never(false),
            ExprKind::Return(v) => {
                let want = self.rets[self.rets.len() - 1].clone();
                match v {
                    Some(v) => self.check(v, &want),
                    None => self.unify(&want, &unit()),
                }
                self.never(false)
            }
            ExprKind::Closure(params, body, _) => {
                let w = unit();
                let t = self.closure(params, body, &w);
                self.closure_type(e.id, t)
            }
            ExprKind::Tuple(items) => {
                if items.is_empty() {
                    return unit();
                }
                let mut tys = Vec::new();
                for i in items {
                    tys.push(self.infer(i));
                }
                tuple(tys)
            }
            ExprKind::Array(items, is_vec) => {
                let v = self.fresh();
                for i in items {
                    self.check(i, &v);
                }
                array_ty(v, items.len(), *is_vec)
            }
            ExprKind::Repeat(x, n, is_vec) => {
                let t = self.infer(x);
                if matches!(&n.kind, ExprKind::Path(p) if p.segs[0] == "_") {
                    self.types[n.id] = con("usize");
                    let len = self.fresh();
                    return Ty::Con("Array".to_string(), vec![t, len]); // `[0; _]`
                }
                self.check(n, &con("usize"));
                if *is_vec {
                    return con1("Vec", t);
                }
                let count = self.count(n);
                if self.choosy.contains("Copy") && count > 1 && !matches!(&x.kind, ExprKind::Path(_) | ExprKind::Block(_)) {
                    self.pending.push(Pending::Bound(t.clone(), con("Copy")));
                }
                Ty::Con("Array".to_string(), vec![t, con(&format!("#{}", count))])
            }
            ExprKind::Struct(p, fields, base) => match self.braces_ctor(&p.canon, p.owner.clone().or(self.by_alias(p)).as_ref()) {
                Some(c) => {
                    if let Some(w) = &want {
                        self.unify(w, &c.ty);
                    }
                    let gens = if c.variant.is_empty() || !p.gens.is_empty() { &p.gens } else { &p.owner_gens };
                    if !gens.is_empty() {
                        // `Pair::<u8> { a, b }`, where Pair may be an alias with parameters of its own
                        if let Ty::Con(n, _) = &c.ty {
                            let low = self.lower(&self.by_alias(p).unwrap_or(Ty::Con(n.clone(), gens.clone())));
                            let t = self.holes(&low);
                            self.unify(&c.ty, &t);
                        }
                    }
                    for f in fields {
                        match c.fields.iter().find(|d| d.name == f.name) {
                            Some(d) => self.check(&f.value, &d.ty),
                            None => die(e.line, &format!("no field `{}`", f.name)),
                        }
                    }
                    if let Some(b) = base {
                        self.check(b, &c.ty);
                    }
                    c.ty
                }
                None => die(e.line, &format!("unknown struct `{}`", p.segs.join("::"))),
            },
            ExprKind::Format(pieces) => {
                for p in pieces {
                    for a in &p.spec_args {
                        self.check(a, &con("usize"));
                    }
                    if let Some(a) = &p.arg {
                        self.infer(a);
                    }
                }
                con("String")
            }
            ExprKind::Macro(name, _) if ["?asm", "?naked_asm", "asm"].contains(&name.as_str()) => die(e.line, "there is no assembler in Ruby"),
            ExprKind::Macro(name, _) if name == "?cfg(miri)" => die(e.line, "this asks what the crate can do on this machine, and it was compiled as for Miri, without its assembly"),
            ExprKind::Macro(name, _) if name.starts_with('?') => die(e.line, &format!("macro `{}!` is not supported", &name[1..])),
            ExprKind::Macro(name, args) => {
                let mut tys = Vec::new();
                for a in args {
                    if tys.len() == 1 && self.is_pointer(&tys[0]) && (name.ends_with("assert_eq") || name.ends_with("assert_ne")) {
                        let want: Ty = tys[0].clone();
                        self.check(a, &want);
                        tys.push(want);
                        continue;
                    }
                    tys.push(self.infer(a));
                }
                match name.as_str() {
                    "format" => con("String"),
                    "format_args" => con("Arguments"),
                    "matches" => con("bool"),
                    "dbg" => tys.remove(1),
                    "write" | "writeln" => {
                        // On a type with its own fmt::Write, it is a call to that. So it is on an io::Write.
                        let mut at = Some(tys[0].clone());
                        while let Some(t) = at {
                            let name = con_name(&self.shallow(&t));
                            let own = self.is_user(&name) || name.starts_with("dyn ");
                            let text = own && !is_borrow(&self.shallow(&t)) && self.traits.contains_key("std::fmt::Write") && self.implements(&t, "std::fmt::Write");
                            if text || (self.traits.contains_key("std::Write") && self.known(&t) && self.implements(&t, "std::Write")) {
                                let mut res = self.find_method(&tys[0], "write_fmt", e.line);
                                let i = self.inst(res.callee.sig, Some(res.recv.clone()), &Vec::new());
                                res.callee = i.callee;
                                self.res.insert(e.id, res);
                                return i.ret;
                            }
                            at = self.deref_step(&t);
                        }
                        let io = ["Stdout", "Stderr", "Vec", "File"].contains(&con_name(&self.full(&tys[0])).as_str());
                        Ty::Con("Result".to_string(), vec![unit(), con(if io { "io::Error" } else { "FmtError" })])
                    }
                    "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
                        if let Some(c) = self.foreign_cmp(&tys[0], &tys[1], "eq") {
                            self.calls.insert(e.id, c);
                        } else {
                            self.unify(&tys[0], &tys[1]);
                        }
                        unit()
                    }
                    "panic" | "unreachable" | "todo" | "unimplemented" => self.never(false),
                    _ => unit(),
                }
            }
        }
    }

    // Only a comparison with another type goes through its own method; `Self == Self` is `==`.
    pub(super) fn foreign_cmp(&mut self, a: &Ty, b: &Ty, name: &str) -> Option<Callee> {
        if has_var(&self.resolved(b)) {
            self.solve_pending(); // `a == Vec::from(&bytes[..])`
        }
        // `impl PartialEq<B> for &A` is found as it stands; std's own impl takes a `&` off both sides.
        let (mut x, mut y) = (self.shallow(a), self.shallow(b));
        let lent = is_borrow(&y);
        loop {
            // A type with itself is what `==` is for.
            let ours = self.is_user(&con_name(&x)) || self.is_user(&con_name(&self.shallow(&strip(&y)))); // or `impl PartialEq<&Dog> for i32`
            let other_type = is_borrow(&x) || ours && (con_name(&x) != con_name(&y) || is_borrow(&y));
            if other_type && self.known(&x) && self.known(&y) {
                let ids = self.operator(&x, name);
                let exact = ids.into_iter().find(|i| is_borrow(&self.sigs[*i].self_ty) == is_borrow(&x) && self.matches(&self.sigs[*i].params[0], &ref_to(y.clone()), &mut HashMap::new()));
                if let Some(id) = exact {
                    let i = self.inst(id, Some(x), &Vec::new());
                    self.unify(&i.params[0], &ref_to(y));
                    return Some(i.callee);
                }
            }
            let (Ty::Ref(inner), Ty::Ref(other)) = (x.clone(), y.clone()) else { break };
            x = self.shallow(&inner);
            y = self.shallow(&other);
        }
        let a = self.shallow(&strip(&self.shallow(a)));
        let b = self.shallow(&strip(&self.shallow(b)));
        let (fa, fb) = (self.resolved(&a), self.resolved(&b));
        let alike = con_name(&a) == con_name(&b) && (fa == fb || has_var(&fa) || has_var(&fb) || !self.is_user(&con_name(&a)));
        if alike || !self.known(&a) || !self.known(&b) {
            return None;
        }
        let ids = self.operator(&a, name);
        // `impl<T> PartialEq<&T> for A` is about references.
        let about_refs = |i: &usize| matches!(&self.sigs[*i].params[0], Ty::Ref(x) if matches!(&**x, Ty::Ref(t) if matches!(&**t, Ty::Param(_))));
        let id = ids.into_iter().find(|i| (lent || !about_refs(i)) && self.matches(&strip(&self.sigs[*i].params[0]), &b, &mut HashMap::new()))?;
        let i = self.inst(id, Some(a), &Vec::new());
        self.unify(&strip(&i.params[0]), &b);
        Some(i.callee)
    }

    // What is behind any references, a Box or an Arc being something by itself.
    pub(super) fn unborrowed(&self, t: &Ty) -> Ty {
        match self.own(t) {
            Ty::Ref(x) | Ty::RefMut(x) => self.unborrowed(&x),
            other => other,
        }
    }

    // The same, with its tag.
    pub(super) fn unborrowed_tagged(&self, t: &Ty) -> Ty {
        match self.tagged(t) {
            Ty::Tag(_, x) if is_borrow(&x) => self.unborrowed_tagged(&x),
            Ty::Ref(x) | Ty::RefMut(x) => self.unborrowed_tagged(&x),
            t if is_own(&t) => t,
            other => match strip(&other) {
                Ty::Var(v) if self.bind[v].is_some() => self.unborrowed_tagged(&Ty::Var(v)), // `Pin<_>`, and `_` is a `&mut T`
                inner => inner,
            },
        }
    }

    pub fn is_pointer(&self, t: &Ty) -> bool {
        let t = self.root(t);
        is_mark(&t, "*ptr") || is_mark(&t, "NonNull")
    }

    pub(super) fn unary(&mut self, e: &Expr, op: &str, inner: &Expr) -> Ty {
        let t = self.infer(inner);
        let t = self.shallow(&t);
        if op == "*" {
            if !self.known(&t) {
                self.solve_pending();
            }
            let place = self.tagged(&self.types[inner.id]);
            if let Some(x) = self.promised_target(&place) {
                return x;
            }
            let own = self.raw(&place);
            let own = if is_mark(&own, "Pin") { self.raw(&peel_one(&own)) } else { own };
            if is_mark(&own, "Box") || is_mark(&own, "AssertUnwindSafe") {
                return peel_one(&own);
            }
            self.settle_object(&t);
            if let Some(x) = contents(&t) {
                return x;
            }
            return match self.step_into(&t) {
                Some(x) => x,
                None => self.shallow(&t), // a Box
            };
        }
        let name = if op == "-" { "neg" } else { "not" };
        let own = self.own(&self.types[inner.id]);
        for s in [own, t.clone(), strip(&t)] {
            let ids = self.operator(&s, name);
            if !ids.is_empty() {
                let i = self.inst(ids[0], Some(s), &Vec::new());
                self.calls.insert(e.id, i.callee);
                return i.ret;
            }
        }
        strip(&t)
    }

    pub(super) fn assign(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> Ty {
        if op == "=" {
            self.renews = true;
            if let ExprKind::Path(p) = &a.kind {
                if p.segs[0] == "_" {
                    self.types[a.id] = self.infer(b);
                    return unit();
                }
            }
            if let ExprKind::Tuple(items) | ExprKind::Array(items, _) = &a.kind {
                let got = self.infer(b);
                if let Ty::Con(n, args) = self.shallow(&got) {
                    let args = if n == "tuple" || args.is_empty() { args } else { vec![args[0].clone(); items.len()] };
                    for (i, t) in items.iter().zip(&args) {
                        let blank = match &i.kind {
                            ExprKind::Path(p) => p.segs[0] == "_",
                            _ => false,
                        };
                        if !blank {
                            let x = self.infer(i);
                            self.unify(&x, t);
                        } else {
                            self.types[i.id] = t.clone();
                        }
                    }
                }
                return unit();
            }
            let t = self.infer(a);
            self.check(b, &t);
            return unit();
        }
        let t = self.infer(a);
        let u = self.infer(b);
        let at = [e.id, b.id, e.line];
        if self.operate_later(op, &t, &u, at).is_none() {
            self.operate(op, &t, &u, at);
        }
        unit()
    }

    fn operate_on(&mut self, op: &str, t: &Ty, u: &Ty, at: [usize; 3]) -> Ty {
        let mut s = self.unborrowed(t);
        if self.operator(&s, op_method(op)).is_empty() {
            s = strip(&s);
        }
        let mut ids = self.operator(&s, op_method(op));
        if !is_user_side(self, &s) {
            // `u32 /= Wrapper` may exist; `u32 /= 10` is still the usual thing.
            ids.retain(|i| self.matches(&strip(&self.sigs[*i].params[0]), &strip(&self.shallow(u)), &mut HashMap::new()));
        }
        if !ids.is_empty() {
            let id = self.pick(&s, &ids, &vec![u.clone()], at[2]);
            let i = self.inst(id, Some(s), &Vec::new());
            self.unify(&i.params[0], u);
            self.lent_operand(at[1], u, &i.params[0]);
            self.calls.insert(at[0], i.callee);
            return unit();
        }
        if op != "<<=" && op != ">>=" && con_name(&s) != "Cow" {
            self.unify(t, u);
        }
        unit()
    }

    // `bytes.as_ref()[..n]`: of what an array, a Vec or a String can be seen as, this is the one that can be cut.
    pub(super) fn settle_as_ref(&mut self, t: &Ty) {
        let wanted = strip(&self.shallow(t));
        let from = self.pending.iter().find_map(|p| match p {
            Pending::AsRef(to, from) if self.shallow(to) == self.shallow(&wanted) => Some(strip(&self.shallow(from))),
            _ => None,
        });
        match from {
            Some(Ty::Con(n, args)) if n == "Vec" || n == "Array" => self.unify(&wanted, &slice_of(args[0].clone())),
            Some(Ty::Con(n, _)) if n == "String" || n == "str" => self.unify(&wanted, &con("str")),
            _ => {}
        }
    }

    // `list *= &other` with `impl MulAssign<&[u64]>`: what is lent may only deref to what is asked for.
    pub(super) fn lent_operand(&mut self, b: usize, have: &Ty, want: &Ty) {
        let (h, w) = (self.shallow(have), self.shallow(want));
        if is_borrow(&h) && is_borrow(&w) && self.is_user(&con_name(&h)) && !is_con(&strip(&w), &con_name(&h)) {
            self.expect.insert(b, w);
        }
    }

    pub(super) fn index(&mut self, e: &Expr, base: &Expr, idx: &Expr) -> Ty {
        let t = self.index_now(e, base, idx);
        if self.given.is_empty() {
            return t;
        }
        // `T: Index<usize, Output = U>`: what is in there is a U.
        let mut of = self.lent_param(&self.types[base.id]);
        for _ in 0..100 {
            let promises = self.tag_of(&of).map(|tag| self.promises(&tag)).unwrap_or_default();
            if let Some(tr) = ["Index", "IndexMut"].into_iter().find(|tr| promises.iter().any(|b| is_mark(b, tr))) {
                return self.output_of(&of, tr, t);
            }
            let Some(next) = (if is_mark(&of, "Box") { unmark(&of) } else { self.promised_target(&of) }) else { break };
            of = self.lent_param(&next);
        }
        t
    }

    fn index_now(&mut self, e: &Expr, base: &Expr, idx: &Expr) -> Ty {
        let bt = self.infer(base);
        let it = self.infer(idx);
        if !self.known(&bt) {
            self.solve_pending();
        }
        if !self.known(&strip(&self.shallow(&bt))) {
            self.settle_as_ref(&bt);
        }
        let mut chain = vec![self.shallow(&bt)];
        let mut led = if self.given.is_empty() { None } else { self.led_by_bounds(&bt) };
        // `impl Index<..> for Box<Mine>` comes before what the box holds.
        let mut whole = self.own(&bt);
        while let Ty::Ref(x) | Ty::RefMut(x) = &whole {
            whole = self.own(x);
        }
        let ids: Vec<usize> = if is_own(&whole) { self.lookup_own(&whole, "index") } else { Vec::new() };
        let ids: Vec<usize> = ids.into_iter().filter(|i| self.sigs[*i].user && self.sigs[*i].trait_name == "Index").collect();
        if !ids.is_empty() {
            let id = self.pick(&whole, &ids, &vec![it.clone()], e.line);
            let i = self.inst(id, Some(whole.clone()), &Vec::new());
            self.unify(&i.params[0], &it);
            self.calls.insert(e.id, i.callee);
            while let Ty::Ref(x) | Ty::RefMut(x) = self.own(&chain[chain.len() - 1]) {
                chain.push(self.shallow(&x));
            }
            self.chains.insert(e.id, chain);
            return match self.shallow(&i.ret) {
                Ty::Ref(x) => *x,
                other => other,
            };
        }
        loop {
            if let Some(next) = led {
                led = if self.given.is_empty() { None } else { self.led_by_bounds(&next) };
                chain.push(next);
                continue;
            }
            let t = self.shallow(&chain[chain.len() - 1]);
            if !self.known(&t) && !self.reveal_with_usual(&t, e.line) {
                // An `impl Index<usize, Output = u8>`
                if let Some(Ty::Con(_, args)) = self.tag_of(&t).and_then(|tag| self.promises(&tag).into_iter().find(|b| is_con(b, "Index"))) {
                    let out = args.iter().find(|a| is_con(a, "=Output")).map(|a| payload(a)[0].clone()).unwrap_or(self.fresh());
                    self.unify(&args[0], &it);
                    self.chains.insert(e.id, chain);
                    return out;
                }
            }
            let is_range = cuts(&strip(&self.shallow(&it)));
            // `impl Index<Span> for [u8]`
            let of_ours = !is_range && self.is_user(&con_name(&self.shallow(&it)));
            let found = match &t {
                Ty::Con(n, args) => match n.as_str() {
                    "Vec" | "Array" | "VecDeque" | "LinkedList" if !of_ours => {
                        if is_range { 
                            self.unify(&it, &con1("Range", con("usize")));
                            Some(slice_of(args[0].clone()))
                        } else {
                            self.unify(&it, &con("usize"));
                            Some(args[0].clone())
                        }
                    }
                    "String" | "str" if !of_ours => {
                        self.unify(&it, &con1("Range", con("usize")));
                        Some(con("str"))
                    }
                    "HashMap" | "BTreeMap" => {
                        self.unify(&it, &args[0]);
                        Some(args[1].clone())
                    }
                    _ => {
                        // An operator needs no trait in scope.
                        let strict = self.strict.replace(false);
                        let mut ids = self.lookup(&t, "index");
                        if ids.iter().any(|i| self.sigs[*i].user && self.sigs[*i].trait_name != "Index") {
                            ids = self.lookup_all(&t, "index").into_iter().filter(|i| self.sigs[*i].trait_name == "Index").collect(); // whatever else of its own is called index
                        }
                        self.strict.set(strict);
                        let ids: Vec<usize> = ids.into_iter().filter(|i| self.sigs[*i].trait_name == "Index" || !self.sigs[*i].user).collect();
                        if ids.is_empty() { None } else {
                            let id = self.pick(&t, &ids, &vec![it.clone()], e.line);
                            let i = self.inst(id, Some(t.clone()), &Vec::new());
                            self.unify(&i.params[0], &it);
                            self.calls.insert(e.id, i.callee);
                            Some(match self.shallow(&i.ret) {
                                Ty::Ref(x) => *x,
                                other => other,
                            })
                        }
                    }
                },
                _ => None,
            };
            if let Some(out) = found {
                self.chains.insert(e.id, chain);
                return out;
            }
            let next = match &t {
                Ty::Con(n, args) if n == "Array" => Some(slice_of(args[0].clone())),
                _ => self.step_into(&t),
            };
            match next {
                Some(next) => {
                    led = if self.given.is_empty() { None } else { self.led_by_bounds(&next) };
                    chain.push(next);
                }
                None => die(e.line, &format!("cannot index into `{}`", show(&self.full(&t)))),
            }
        }
    }

    pub(super) fn field(&mut self, e: &Expr, t: &Ty, name: &str) -> Ty {
        if !self.known(t) {
            self.solve_pending();
            self.settle_object(t);
        }
        if name == "_0" {
            // `AssertUnwindSafe(x).0`: in Ruby that is x all along.
            let mut own = self.raw(t);
            while let Ty::Ref(x) | Ty::RefMut(x) = &own {
                own = self.raw(x);
            }
            if let (Ty::Con(_, args), true) = (&own, is_mark(&own, "AssertUnwindSafe")) {
                self.through.insert(e.id);
                return args[0].clone();
            }
        }
        let mut chain = vec![self.shallow(t)];
        // (Of what an `impl Deref<Target = Inner>` is, nobody can say which fields it has itself.)
        let mut led = if self.given.is_empty() { None } else { self.led_by_bounds(t) };
        loop {
            if let Some(next) = led {
                led = if self.given.is_empty() { None } else { self.led_by_bounds(&next) };
                chain.push(next);
                continue;
            }
            let cur = self.shallow(&chain[chain.len() - 1]);
            if let Ty::Con(n, args) = &cur {
                if n == "tuple" {
                    let i: usize = name[1..].parse().unwrap();
                    self.chains.insert(e.id, chain);
                    return args[i].clone();
                }
                let field = self.structs.get(n).and_then(|s| s.fields.iter().find(|f| f.name == name && n != "ManuallyDrop" && (!self.is_user(n) || self.sees(f.seen_in))).map(|f| (s.generics.clone(), f.ty.clone())));
                if let Some((generics, ty)) = field {
                    self.chains.insert(e.id, chain);
                    return self.field_ty(&generics, args, &ty);
                }
            }
            if let Ty::Var(_) = &cur {
                if self.reveal_with_usual(&cur, e.line) {
                    continue;
                }
                die(e.line, &format!("cannot infer the type of `.{}`'s owner; add an annotation", name));
            }
            match self.step_into(&cur) {
                Some(next) => {
                    led = if self.given.is_empty() { None } else { self.led_by_bounds(&next) };
                    chain.push(next);
                }
                // What macros write sees more than this knows.
                None if self.strict.replace(false) => {
                    let t = self.field(e, t, name);
                    self.strict.set(true);
                    return t;
                }
                None => die(e.line, &format!("no field `{}` on `{}`", name, show(&self.full(t)))),
            }
        }
    }

    // `(x + y).abs()`, where all that is known of x is a `T: Real + Add<Output = T>`: the sum is a T as well, and has Real's `abs`.
    pub(super) fn promised_output(&self, x: &Expr, tr: &str, made: Ty) -> Ty {
        self.output_of(&self.types[x.id], tr, made)
    }

    fn output_of(&self, x: &Ty, tr: &str, made: Ty) -> Ty {
        let Some(tag) = self.tag_of(x).filter(|_| !tr.is_empty()) else { return made };
        let Some(Ty::Con(_, args)) = self.promises(&tag).into_iter().find(|b| is_mark(b, tr)) else { return made };
        match args.iter().find(|a| is_con(a, "=Output")).map(|a| payload(a)[0].clone()) {
            Some(Ty::Param(n)) if n == "Self" => Ty::Tag(tag, Box::new(made)),
            Some(said) => match self.tagged(&said) {
                Ty::Tag(n, x) if self.full_own(&x) == self.full_own(&made) => Ty::Tag(n, Box::new(made)),
                _ => made,
            },
            None => self.with_tag(&tag, "Output", made),
        }
    }

    pub(super) fn compare(&mut self, id: usize, op: &str, ta: &Ty, tb: &Ty) {
        let (ra, rb) = (self.shallow(ta), self.shallow(tb));
        let (sa, sb) = (self.shallow(&strip(&ra)), self.shallow(&strip(&rb)));
        let cmp = if op == "==" || op == "!=" { "eq" } else { "partial_cmp" };
        let own = match op {
            "!=" => "ne",
            "<" => "lt",
            "<=" => "le",
            ">" => "gt",
            ">=" => "ge",
            _ => cmp,
        };
        let own = if own == cmp { None } else { self.foreign_cmp(ta, tb, own) };
        if let Some(c) = own.or_else(|| self.foreign_cmp(ta, tb, cmp)) {
            self.calls.insert(id, c);
            return;
        }
        if con_name(&sa) == con_name(&sb) || !self.known(&sa) || !self.known(&sb) || con_name(&sa) == "_" || con_name(&sb) == "_" {
            self.unify(&sa, &sb);
        } else {
            self.unify(&ra, &rb);
        }
    }

    // What is still open is taken for the same as what it is compared with: this one, or all of them.
    pub(super) fn compare_alike(&mut self, only: Option<&Ty>) {
        for p in std::mem::take(&mut self.pending) {
            match p {
                Pending::Compared(a, b, _, _) if only.is_none_or(|t| [&a, &b].iter().any(|x| self.shallow(&strip(&self.shallow(x))) == *t)) => {
                    let (a, b) = (strip(&self.shallow(&a)), strip(&self.shallow(&b)));
                    self.unify(&a, &b);
                }
                // As if there were std's impls only.
                Pending::Operated(a, b, out, at, op) if only.is_none_or(|t| [&b, &out].iter().any(|x| self.shallow(x) == *t)) => {
                    for x in [&a, &b] {
                        if !self.known(x) {
                            self.compare_alike(Some(&self.shallow(x))); // `(5i64 - q) * r`: first what is in the parentheses
                        }
                    }
                    if !self.known(&b) {
                        self.unify(&b, &a);
                    }
                    let t = self.operate(&op, &a, &b, at);
                    self.unify(&out, &t);
                }
                other => self.pending.push(other),
            }
        }
    }

    // Is it too early to say whose operator that is? The program has some for this kind of number, and what the other operand is only
    // shows later; or one of them comes out of such a thing. If so: what will come out of it.
    fn operate_later(&mut self, op: &str, a: &Ty, b: &Ty, at: [usize; 3]) -> Option<Ty> {
        let (a, right) = (strip(&self.shallow(a)), self.shallow(b));
        let open = matches!(right, Ty::Var(v) if self.kinds[v] == 'a') && scalar(&a) && !self.operator(&a, op_method(op)).is_empty();
        if !open && !self.pending.iter().any(|p| matches!(p, Pending::Operated(_, _, out, _, _) if [&a, &right].contains(&&self.shallow(out)) && !self.known(out))) {
            return None;
        }
        let out = self.fresh();
        self.pending.push(Pending::Operated(a, b.clone(), out.clone(), at, op.to_string()));
        Some(out)
    }

    pub(super) fn binary(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> Ty {
        let ta = self.infer(a);
        // `p == &x`: whatever a pointer is compared with becomes one.
        if self.is_pointer(&ta) && op != "&&" && op != "||" {
            self.check(b, &ta);
            return con("bool");
        }
        let tb = self.infer(b);
        if op == "&&" || op == "||" {
            for t in [&ta, &tb] {
                if let Ty::Var(_) = self.shallow(t) {
                    self.unify(t, &con("bool"));
                }
            }
            return con("bool");
        }
        if !self.known(&ta) || !self.known(&tb) {
            self.solve_pending();
        }
        let ra = self.shallow(&ta);
        let rb = self.shallow(&tb);
        // `x != key` with a key that is a `&i32`, and nothing known of x: then x is one, too.
        for (x, y) in [(&ra, &rb), (&rb, &ra)] {
            let number = |t: &Ty| matches!(self.shallow(&strip(t)), Ty::Var(v) if self.kinds[v] != 'a') || scalar(&self.shallow(&strip(t)));
            if matches!(x, Ty::Var(v) if self.kinds[*v] == 'a') && matches!(y, Ty::Ref(_)) && number(y) {
                self.unify(x, y);
            }
        }
        let (ra, rb) = (self.shallow(&ra), self.shallow(&rb));
        let sa = self.shallow(&strip(&ra));
        let sb = self.shallow(&strip(&rb));
        if compares(op) {
            // `let name = item.into(); if name == "def"`: what a name is, something else says, and "def" only if nothing does.
            let open = |x: &Ty, y: &Ty| matches!(x, Ty::Var(v) if self.kinds[*v] == 'a') && self.known(y) && !scalar(y);
            if open(&sa, &sb) || open(&sb, &sa) {
                self.pending.push(Pending::Compared(ta, tb, e.id, op.to_string()));
            } else {
                self.compare(e.id, op, &ta, &tb);
            }
            return con("bool");
        }
        let at = [e.id, b.id, e.line];
        self.operate_later(op, &ta, &tb, at).unwrap_or_else(|| self.operate(op, &ta, &tb, at))
    }

    // What comes out of `a op b`, or `a op= b`, that is no comparison.
    pub(super) fn operate(&mut self, op: &str, ta: &Ty, tb: &Ty, at: [usize; 3]) -> Ty {
        let [whole, second, line] = at;
        if op.ends_with('=') {
            return self.operate_on(op, ta, tb, at);
        }
        let (ra, rb) = (self.shallow(ta), self.shallow(tb));
        let sa = self.shallow(&strip(&ra));
        let sb = self.shallow(&strip(&rb));
        // `3 * duration`: which integer (or float) the literal is depends on who can multiply one.
        if let (Ty::Var(v), Ty::Con(n, _)) = (&sa, &sb) {
            let owners: &[&str] = match self.kinds[*v] {
                'i' if self.is_user(n) => &["i32", "i64", "u32", "u64", "usize", "u8", "u16", "i8", "i16", "i128", "u128", "isize"],
                'f' if self.is_user(n) => &["f64", "f32"],
                _ => &[],
            };
            for owner in owners {
                let ids = self.under(owner, op_method(op));
                let as_is = ids.iter().copied().find(|i| self.matches(&self.sigs[*i].params[0], &rb, &mut HashMap::new())); // `Add<M>` and `Add<&M>`
                if let Some(id) = as_is.or_else(|| ids.into_iter().find(|i| self.matches(&strip(&self.sigs[*i].params[0]), &sb, &mut HashMap::new()))) {
                    self.unify(&sa, &con(owner));
                    let i = self.inst(id, Some(con(owner)), &Vec::new());
                    self.unify(&i.params[0], &rb);
                    self.calls.insert(whole, i.callee);
                    return i.ret;
                }
            }
        }
        // `&a + b` is what `impl Add<B> for &A` says and nothing else: operators take no reference off.
        let (left, right) = (self.own(ta), self.own(tb));
        if self.known(&left) && self.known(&right) {
            let exact = self.operator(&left, op_method(op)).into_iter().find(|i| {
                let s = &self.sigs[*i];
                let mut map = HashMap::new();
                let same = is_borrow(&s.self_ty) == is_borrow(&left) || matches!(s.self_ty, Ty::Param(_));
                same && self.matches(&s.self_ty, &left, &mut map) && self.matches(&s.params[0], &right, &mut map) && self.bounds_hold(&s.bounds, &map)
            });
            if let Some(id) = exact {
                let i = self.inst(id, Some(left), &Vec::new());
                self.unify(&i.params[0], &right);
                self.calls.insert(whole, i.callee);
                return i.ret;
            }
        }
        let bare = self.unborrowed(ta);
        for s in [&bare, &ra, &sa] {
            let ids = self.operator(s, op_method(op));
            if ids.is_empty() {
                continue;
            }
            // `u64 | Mask` may be the program's, and then `u64 | u64` still is not: no complaint if none fits.
            let id = self.pick(s, &ids, &vec![rb.clone()], if is_user_side(self, &sa) { line } else { 0 });
            if !is_user_side(self, &sa) && !self.matches(&strip(&self.sigs[id].params[0]), &sb, &mut HashMap::new()) {
                continue;
            }
            let i = self.inst(id, Some(s.clone()), &Vec::new());
            self.unify(&i.params[0], &rb);
            self.lent_operand(second, tb, &i.params[0]);
            self.calls.insert(whole, i.callee);
            return i.ret;
        }
        let na = con_name(&sa);
        if na == "str" || na == "String" {
            if let Ty::Con(n, args) = &sb {
                if n == "Cow" {
                    self.unify(&args[0], &con("str"));
                }
            }
            return con("String");
        }
        if na == "HashSet" || na == "BTreeSet" || na == "Cow" {
            return sa;
        }
        if op != "<<" && op != ">>" {
            self.unify(&sa, &sb);
        }
        sa
    }
}
