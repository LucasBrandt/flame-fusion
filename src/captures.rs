// What a closure or an `async` block holds, by rustc's rules (compiler/rustc_hir_typeck/src/upvar.rs). For whoever asks how large it
// is, whatever is not certain is an Err that says why, and then nobody gets a size. For code generation those doubts do not matter:
// they are about whether it holds a reference or a copy of one.
use std::collections::HashSet;

use crate::ast::*;
use crate::infer::*;
use crate::memory::is_box;
use crate::names::position;

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Use {
    Shared,
    Mut,
    Value,
}

// A variable from outside, or a part of one: `(*x.0).name`.
#[derive(Clone, Debug)]
struct Held {
    root: usize,
    spent: bool,
    steps: Vec<Step>,
    ty: Ty,
    cut: bool, // an element of a list stands for the list, and nothing further down matters
}

#[derive(Clone, PartialEq, Debug)]
struct Step {
    field: String, // or * for what a reference or a Box leads to
    of: Ty,
}

// A variable from outside, or a field of one, up to the first reference or Box on the way.
pub struct Captured {
    pub root: usize,
    pub path: Vec<String>,
    pub by: Use,
    pub copy: bool,
    pub spent: bool, // moved on, and not only looked at
}

impl Held {
    fn cut_to(&mut self, keep: usize) {
        if keep < self.steps.len() {
            self.ty = self.steps[keep].of.clone();
            self.steps.truncate(keep);
        }
    }
}

struct Finder<'a> {
    cx: &'a Cx,
    inner: HashSet<usize>, // the patterns whose variables are the closure's own
    moves: bool,
    found: Vec<(Held, Use)>,
    doubt: Option<String>,
}

fn collect(p: &Pat, out: &mut HashSet<usize>) {
    out.insert(p.id);
    p.parts().into_iter().for_each(|x| collect(x, out));
}

fn collect_block(b: &Block, out: &mut HashSet<usize>) {
    for s in &b.stmts {
        if let Stmt::Let(p, _, _, _) = s {
            collect(p, out);
        }
    }
}

// Every variable that is made in here.
fn own_patterns(e: &Expr) -> HashSet<usize> {
    let mut out = HashSet::new();
    walk(e, &mut |e| match &e.kind {
        ExprKind::Block(b) | ExprKind::Loop(_, b) | ExprKind::While(_, _, b) | ExprKind::Labeled(_, b) | ExprKind::Async(b, _) => collect_block(b, &mut out),
        ExprKind::If(_, b, _) => collect_block(b, &mut out),
        ExprKind::For(_, p, _, b) => {
            collect(p, &mut out);
            collect_block(b, &mut out);
        }
        ExprKind::Let(p, _) => collect(p, &mut out),
        ExprKind::Match(_, arms) => arms.iter().for_each(|a| collect(&a.pat, &mut out)),
        ExprKind::Closure(params, _, _) => params.iter().for_each(|p| collect(&p.pat, &mut out)),
        _ => {}
    });
    out
}

impl Cx {
    // The types of what `|params| body` holds.
    pub fn held_by(&self, e: &Expr) -> Result<Vec<Ty>, String> {
        let (held, doubt) = self.places_held(e);
        doubt.map_or(Ok(()), Err)?;
        Ok(held.into_iter().map(|(p, by)| match by {
            Use::Value => p.ty,
            Use::Mut => mut_to(p.ty),
            Use::Shared => ref_to(p.ty),
        }).collect())
    }

    // What it takes along, in the order that it has it in.
    pub fn captured(&self, e: &Expr) -> Vec<Captured> {
        self.places_held(e).0.into_iter().map(|(p, by)| {
            let open = p.steps.iter().position(|s| s.field == "*").unwrap_or(p.steps.len());
            let ty = p.steps.get(open).map_or(&p.ty, |s| &s.of);
            Captured { root: p.root, by, copy: self.is_copy(ty), spent: p.spent, path: p.steps[..open].iter().map(|s| s.field.clone()).collect() }
        }).collect()
    }

    fn field_at(&self, s: &Step) -> usize {
        let Ty::Con(n, _) = &s.of else { return 0 };
        let fields = match (self.structs.get(n), self.enums.get(n)) {
            (Some(d), _) => &d.fields,
            (_, Some(d)) => &d.variants[0].fields,
            _ => return position(&s.field).and_then(|n| n.parse().ok()).unwrap_or(0),
        };
        fields.iter().position(|f| f.name == s.field).unwrap_or(0)
    }

    fn places_held(&self, e: &Expr) -> (Vec<(Held, Use)>, Option<String>) {
        let moves = matches!(e.kind, ExprKind::Closure(_, _, true) | ExprKind::Async(_, Takes::All));
        let mut f = Finder { cx: self, inner: own_patterns(e), moves, found: Vec::new(), doubt: None };
        let whole = self.edition(e.id) < 2021;
        match &e.kind {
            ExprKind::Closure(_, body, _) => f.used(body, None),
            ExprKind::Async(b, _) => f.block(b),
            _ => {}
        }
        if whole {
            // It takes whatever else it mentions, even if that is only `let _ = x;`.
            walk(e, &mut |x| if matches!(x.kind, ExprKind::Path(_)) {
                f.used(x, Some(Use::Shared));
            });
        }
        let mut out: Vec<(Held, Use)> = Vec::new();
        let mut roots: Vec<usize> = Vec::new();
        for (p, by) in std::mem::take(&mut f.found) {
            if !roots.contains(&p.root) {
                roots.push(p.root);
            }
            let spent = p.spent || by == Use::Value && matches!(p.ty, Ty::Con(_, _));
            let (p, by) = f.settled(p, by, whole);
            // Of `x.a` and `x`, only x; and it is taken the way that the stronger of the two needs.
            let under = |a: &Held, b: &Held| a.root == b.root && b.steps.len() >= a.steps.len() && a.steps.iter().zip(&b.steps).all(|(x, y)| x.field == y.field);
            let (mut p, mut by) = (Held { spent, ..p }, by);
            let mut all = Vec::new();
            let mut covered = false;
            for (mut q, other) in out {
                if under(&q, &p) {
                    covered = true;
                    q.spent = q.spent || p.spent;
                    all.push((q, if other < by { by } else { other }));
                } else if under(&p, &q) {
                    by = if other > by { other } else { by };
                    p.spent = p.spent || q.spent;
                } else {
                    all.push((q, other));
                }
            }
            if !covered {
                all.push((p, by));
            }
            out = all;
        }
        // As they come up, and parts of the same variable as they are in there.
        if out.len() > 1 {
            out.sort_by_key(|(p, _)| (roots.iter().position(|r| *r == p.root), p.steps.iter().map(|s| self.field_at(s)).collect::<Vec<_>>()));
        }
        (out, f.doubt)
    }
}

impl Finder<'_> {
    fn unsure(&mut self, why: &str) {
        if self.doubt.is_none() {
            self.doubt = Some(why.to_string());
        }
    }

    fn ty_of(&self, p: &Pat) -> Ty {
        self.cx.exact(&self.cx.types[p.id])
    }

    fn ty(&self, e: &Expr) -> Ty {
        self.cx.exact(&self.cx.types[e.id])
    }

    // What becomes of a place once all is known about how it is used.
    fn settled(&self, p: Held, by: Use, whole: bool) -> (Held, Use) {
        let mut p = p;
        let mut by = by;
        let mut keep = p.steps.len();
        if whole {
            keep = 0;
        }
        // It does not take a part of a union, nor a reference to one of something packed.
        keep = keep.min(p.steps.iter().position(|s| s.field != "*" && matches!(&s.of, Ty::Con(n, _) if self.cx.structs.get(n).is_some_and(|s| s.is_union || by != Use::Value && s.repr.iter().any(|r| r.starts_with("packed"))))).unwrap_or(keep));
        let first = p.steps.iter().position(|s| s.field == "*").unwrap_or(keep);
        if self.moves {
            by = Use::Value;
            keep = keep.min(first);
        } else if by == Use::Value {
            keep = keep.min(first);
        }
        if by != Use::Value {
            // Through a shared reference, a copy of that is as good.
            let last = p.steps[..keep].iter().rposition(|s| s.field == "*");
            if let Some(i) = last.filter(|i| matches!(p.steps[*i].of, Ty::Ref(_))) {
                keep = i + 1;
            }
        }
        p.cut_to(keep);
        // Of what has a destructor, only copies of parts.
        if by == Use::Value && !self.cx.is_copy(&p.ty) {
            let whole = p.steps.iter().position(|s| self.cx.has_impl(&s.of, "Drop"));
            p.cut_to(whole.unwrap_or(keep));
        }
        (p, by)
    }

    fn record(&mut self, p: Held, by: Use) {
        self.found.push((p, by));
    }

    fn step(&self, p: &Held, field: &str, ty: Ty) -> Held {
        let mut p = p.clone();
        if !p.cut {
            p.steps.push(Step { field: field.to_string(), of: std::mem::replace(&mut p.ty, ty) });
        }
        p
    }

    // What a value of this type is taken as, if it is simply used.
    fn taken(&mut self, p: &Held) -> Use {
        if !self.moves {
            // Whether this is the reference or, by a silent `&*`, what it leads to, makes two words of one.
            if let Ty::Ref(x) | Ty::RefMut(x) = &p.ty {
                if self.cx.is_unsized(x) {
                    self.unsure("a closure that uses a reference to a slice, a str or a trait object by its value");
                }
            }
        }
        if self.cx.is_copy(&p.ty) { Use::Shared } else { Use::Value }
    }

    // `e`, looked at (Some) or taken (None).
    fn used(&mut self, e: &Expr, by: Option<Use>) {
        if !matches!(&e.kind, ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Index(_, _)) && !matches!(&e.kind, ExprKind::Unary(op, _) if op == "*") {
            return self.value(e);
        }
        if let Some(p) = self.place(e, by.unwrap_or(Use::Shared)) {
            let by = match by {
                Some(by) => by,
                None => self.taken(&p),
            };
            self.record(p, by);
        }
    }

    // The place that `e` names, if it belongs to a variable from outside, and nothing else has to run to get there.
    fn place(&mut self, e: &Expr, by: Use) -> Option<Held> {
        match &e.kind {
            ExprKind::Path(_) => {
                let root = *self.cx.meant.get(&e.id)?;
                if self.inner.contains(&root) { None } else { Some(Held { root, spent: false, steps: Vec::new(), ty: self.ty(e), cut: false }) }
            }
            ExprKind::Field(x, name) => {
                let p = self.place(x, by)?;
                let depth = self.cx.chains.get(&e.id).map(|c| c.len()).unwrap_or(1) - 1;
                let mut p = self.led(p, depth, by)?;
                while !p.cut && is_box(&p.ty) {
                    p = self.led(p, 1, by)?; // no step in the chain, see below
                }
                if let Ty::Con(n, _) = &p.ty {
                    if self.cx.structs.get(n).is_some_and(|s| s.is_union || s.repr.iter().any(|r| r.starts_with("packed"))) {
                        self.unsure("a closure that uses a part of a union or of a packed struct");
                    }
                }
                Some(self.step(&p, name, self.ty(e)))
            }
            ExprKind::Index(x, i) => {
                self.used(i, None);
                let mut p = self.place(x, by)?;
                while !p.cut && (matches!(p.ty, Ty::Ref(_) | Ty::RefMut(_)) || is_box(&p.ty)) {
                    p = self.led(p, 1, by)?;
                }
                if self.cx.res.contains_key(&e.id) || !is_con(&p.ty, "Array") && !is_slice(&p.ty) {
                    self.record(p, by);
                    return None;
                }
                p.cut = true;
                Some(p)
            }
            ExprKind::Unary(op, x) if op == "*" => {
                let p = self.place(x, by)?;
                self.led(p, 1, by)
            }
            _ => {
                self.value(e);
                None
            }
        }
    }

    // `depth` dereferences further. A Deref that is somebody's code borrows what it is asked of, and that is all.
    fn led(&mut self, p: Held, depth: usize, by: Use) -> Option<Held> {
        let mut p = p;
        for _ in 0..depth {
            let next = match &p.ty {
                _ if p.cut => return Some(p),
                Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                t if is_box(t) => unmark(t).unwrap_or(t.clone()),
                t if is_con(t, "*ptr") => {
                    self.record(p, Use::Shared);
                    return None;
                }
                _ => {
                    self.record(p, if by == Use::Shared { Use::Shared } else { Use::Mut });
                    return None;
                }
            };
            p = self.step(&p, "*", next);
        }
        Some(p)
    }

    fn all(&mut self, list: &[Expr]) {
        list.iter().for_each(|x| self.used(x, None));
    }

    fn block(&mut self, b: &Block) {
        for s in &b.stmts {
            match s {
                Stmt::Let(p, _, Some(x), els) => {
                    self.matched(x, &[p]);
                    if let Some(b) = els {
                        self.block(b);
                    }
                }
                Stmt::Let(_, _, None, _) => {}
                // `x;` moves it, too.
                Stmt::Expr(x) => self.used(x, None),
            }
        }
        if let Some(x) = &b.tail {
            self.used(x, None);
        }
    }

    // Closures, blocks and calls: whatever has a value of its own.
    fn value(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Int(_, _) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Bool(_) | ExprKind::Path(_) | ExprKind::Continue(_) => {}
            ExprKind::Ref(m, x) => self.used(x, Some(if *m { Use::Mut } else { Use::Shared })),
            ExprKind::Unary(op, x) if op.starts_with("&raw") => self.used(x, Some(if op == "&raw mut" { Use::Mut } else { Use::Shared })),
            ExprKind::Unary(_, x) | ExprKind::Cast(x, _) | ExprKind::Try(x) => self.used(x, None),
            ExprKind::Binary(op, a, b) => {
                let compares = compares(op);
                for x in [a, b] {
                    let plain = matches!(self.ty(x), Ty::Con(n, _) if is_int(&n) || is_float(&n) || n == "bool" || n == "char");
                    self.used(x, if compares && !plain { Some(Use::Shared) } else { None });
                }
            }
            ExprKind::Assign(_, p, x) => {
                if matches!(p.kind, ExprKind::Tuple(_) | ExprKind::Array(_, _) | ExprKind::Struct(_, _, _) | ExprKind::Call(_, _)) {
                    self.unsure("a closure with a destructuring assignment");
                    self.used(x, None);
                    return self.assigned(p);
                }
                self.used(p, Some(Use::Mut));
                self.used(x, None);
            }
            ExprKind::Call(f, args) => {
                let t = self.ty(f);
                if !self.moves && !is_con(&t, "fnptr") && !is_con(&t, "fnitem") && self.place(f, Use::Shared).is_some() {
                    self.unsure("a closure that calls another without `move`");
                }
                self.used(f, Some(Use::Shared));
                self.all(args);
            }
            ExprKind::Method(x, _, _, args) => {
                self.receiver(e, x);
                self.all(args);
            }
            ExprKind::Range(a, b, _) => a.iter().chain(b).for_each(|x| self.used(x, None)),
            ExprKind::If(c, then, els) => {
                self.used(c, None);
                self.block(then);
                els.iter().for_each(|x| self.used(x, None));
            }
            ExprKind::Let(p, x) => self.matched(x, &[p]),
            ExprKind::Match(x, arms) => {
                self.matched(x, &arms.iter().map(|a| &a.pat).collect::<Vec<_>>());
                for a in arms {
                    a.guard.iter().for_each(|g| self.used(g, None));
                    self.used(&a.body, None);
                }
            }
            ExprKind::Block(b) | ExprKind::Loop(_, b) | ExprKind::Labeled(_, b) => self.block(b),
            ExprKind::While(_, c, b) => {
                self.used(c, None);
                self.block(b);
            }
            ExprKind::For(_, _, x, b) => {
                self.used(x, None);
                self.block(b);
            }
            ExprKind::Break(_, x) | ExprKind::Return(x) => x.iter().for_each(|x| self.used(x, None)),
            ExprKind::Tuple(l) | ExprKind::Array(l, _) => self.all(l),
            ExprKind::Repeat(x, _, _) => self.used(x, None),
            ExprKind::Struct(_, fields, base) => {
                fields.iter().for_each(|f| self.used(&f.value, None));
                let Some(base) = base else { return };
                if !matches!(&base.kind, ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Index(_, _) | ExprKind::Unary(_, _)) {
                    return self.value(base);
                }
                let Some(p) = self.place(base, Use::Shared) else { return };
                self.unsure("a closure with `..base` from outside");
                let Ty::Con(n, args) = &p.ty else { return };
                let Some(s) = self.cx.structs.get(n) else { return self.record(p, Use::Shared) };
                for (f, ty) in s.fields.iter().zip(self.cx.fields_of(&s.generics, args, &s.fields)) {
                    if !fields.iter().any(|x| x.name == f.name) {
                        let part = self.step(&p, &f.name, ty);
                        let by = self.taken(&part);
                        self.record(part, by);
                    }
                }
            }
            ExprKind::Format(pieces) => {
                for p in pieces {
                    p.arg.iter().chain(&p.spec_args).for_each(|x| self.used(x, Some(Use::Shared)));
                }
            }
            ExprKind::Closure(_, _, _) | ExprKind::Async(_, _) => {
                let (list, doubt) = self.cx.places_held(e);
                for (p, by) in list.into_iter().filter(|(p, _)| !self.inner.contains(&p.root)).collect::<Vec<_>>() {
                    let by = if by == Use::Value { self.taken(&p) } else { by };
                    // (A `&mut` that is used is only lent on. This one is gone. A closure may be Copy, and nobody knows here.)
                    self.record(Held { spent: by == Use::Value && !matches!(p.ty, Ty::Fn(_, _)), ..p }, by);
                }
                if matches!(e.kind, ExprKind::Async(_, _)) {
                    self.unsure("a closure with async code in it");
                }
                doubt.iter().for_each(|why| self.unsure(why));
            }
            ExprKind::Field(_, _) | ExprKind::Index(_, _) => self.used(e, None),
            ExprKind::Await(x) => {
                self.unsure("a closure with async code in it");
                self.used(x, None);
            }
            ExprKind::Macro(name, args) => match name.trim_start_matches("debug_") {
                "println" | "print" | "eprintln" | "eprint" | "format" | "format_args" | "panic" | "unreachable" | "todo" | "unimplemented" | "matches" => args.iter().for_each(|x| self.value(x)),
                "assert" => self.all(args),
                "assert_eq" | "assert_ne" => args.iter().for_each(|x| self.used(x, Some(Use::Shared))),
                _ => {
                    self.unsure(&format!("a closure with `{}!` in it", name));
                    let by = match name.as_str() {
                        "vec" | "dbg" => None,
                        "write" | "writeln" => Some(Use::Mut),
                        _ => Some(Use::Shared),
                    };
                    args.iter().for_each(|x| self.used(x, by));
                }
            },
        }
    }

    // What `x.name(..)` has of x.
    fn receiver(&mut self, e: &Expr, x: &Expr) {
        let Some(res) = self.cx.res.get(&e.id) else { return self.unsure("a closure with a method nobody looked up") };
        let kind = self.cx.sigs[res.callee.sig].self_kind;
        let depth = res.chain.len() - 1;
        let by = match kind {
            SelfKind::Mut => Use::Mut,
            _ => Use::Shared,
        };
        if !matches!(&x.kind, ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Index(_, _) | ExprKind::Unary(_, _)) {
            return self.value(x);
        }
        let Some(p) = self.place(x, by) else { return };
        // A Box is no step in the chain, but there may be one.
        let boxed = depth > 0 || is_box(&p.ty);
        let Some(p) = self.led(p, depth, by) else { return };
        if boxed && !self.moves && self.cx.is_unsized(&peel(&p.ty)) && !matches!(p.ty, Ty::Con(_, _)) {
            self.unsure("a closure that calls a method through several references");
        }
        let by = if kind == SelfKind::Value || kind == SelfKind::Static { self.taken(&p) } else { by };
        self.record(p, by);
    }

    // `(a, b.c) = ..`
    fn assigned(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Tuple(l) | ExprKind::Array(l, _) | ExprKind::Call(_, l) => l.iter().for_each(|x| self.assigned(x)),
            ExprKind::Struct(_, fields, _) => fields.iter().for_each(|f| self.assigned(&f.value)),
            _ => self.used(e, Some(Use::Mut)),
        }
    }

    fn matched(&mut self, x: &Expr, pats: &[&Pat]) {
        if pats.iter().all(|p| matches!(p.kind, PatKind::Wild)) && matches!(x.kind, ExprKind::Path(_) | ExprKind::Field(_, _)) {
            return; // `let _ = x;` does not touch it
        }
        if !matches!(&x.kind, ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Index(_, _)) && !matches!(&x.kind, ExprKind::Unary(op, _) if op == "*") {
            return self.value(x);
        }
        let Some(p) = self.place(x, Use::Shared) else { return };
        pats.iter().for_each(|pat| self.pattern(&p, pat, None));
    }

    // `below`: under a reference, names are references, too.
    fn pattern(&mut self, p: &Held, pat: &Pat, below: Option<Use>) {
        let mut p = p.clone();
        let mut below = below;
        if !matches!(pat.kind, PatKind::Wild | PatKind::Rest | PatKind::Bind(_, _, _, _) | PatKind::Ref(_) | PatKind::Or(_)) {
            while let Ty::Ref(x) | Ty::RefMut(x) = &p.ty.clone() {
                let shared = matches!(p.ty, Ty::Ref(_)) || below == Some(Use::Shared);
                below = Some(if shared { Use::Shared } else { Use::Mut });
                p = self.step(&p, "*", *x.clone());
            }
        }
        let Ty::Con(name, args) = &p.ty.clone() else {
            if !matches!(pat.kind, PatKind::Bind(_, _, _, _) | PatKind::Wild | PatKind::Ref(_) | PatKind::Or(_)) {
                self.record(p, Use::Shared);
                return;
            }
            return self.bound(&p, pat, below);
        };
        let several = matches!(name.as_str(), "Option" | "Result" | "Poll" | "Bound" | "Cow") || self.cx.enums.get(name).is_some_and(|e| e.variants.len() > 1 || e.open);
        let fields = |variant: &str| -> Option<(Vec<String>, Vec<Ty>)> {
            let (generics, fields) = match (self.cx.structs.get(name), self.cx.enums.get(name)) {
                (Some(s), _) => (&s.generics, &s.fields),
                (_, Some(e)) => (&e.generics, &e.variants.iter().find(|v| v.name == variant)?.fields),
                _ => return None,
            };
            Some((fields.iter().map(|f| f.name.clone()).collect(), self.cx.fields_of(generics, args, fields)))
        };
        let last = |ids: &Vec<String>| ids.last().cloned().unwrap_or_default();
        let parts: Vec<(String, Ty, &Pat)> = match &pat.kind {
            PatKind::Tuple(items) => in_order(items, args),
            PatKind::TupleStruct(ids, items) => match (last(ids).as_str(), fields(&last(ids))) {
                (_, Some((_, types))) => in_order(items, &types),
                ("Some" | "Ok" | "Ready" | "Included" | "Excluded", _) => in_order(items, &args[..1]),
                ("Err", _) if args.len() > 1 => in_order(items, &args[1..2]),
                _ => return self.unsure("a closure that matches one of std's enums"),
            },
            PatKind::Struct(ids, items) => match fields(&last(ids)) {
                Some((names, types)) => items.iter().filter_map(|i| {
                    names.iter().position(|n| *n == i.name).map(|at| (i.name.clone(), types[at].clone(), &i.pat))
                }).collect(),
                None => return self.unsure("a closure that matches one of std's enums"),
            },
            PatKind::Slice(items) => {
                p.cut = true;
                if !is_con(&p.ty, "Array") {
                    self.record(p.clone(), Use::Shared); // how long it is
                }
                items.iter().map(|i| (String::new(), args[0].clone(), i)).collect()
            }
            PatKind::Path(_) if !several => return,
            PatKind::Path(_) => Vec::new(),
            PatKind::Lit(_) | PatKind::Range(_, _, _) => return self.record(p, Use::Shared),
            _ => return self.bound(&p, pat, below),
        };
        if several {
            self.record(p.clone(), Use::Shared); // which one it is
        }
        for (field, ty, pat) in parts {
            let mut part = self.step(&p, &field, ty.clone());
            if p.cut {
                part.ty = ty;
                if let Some(by) = self.binds(&part, pat, below) {
                    self.record(p.clone(), by);
                }
                continue;
            }
            self.pattern(&part, pat, below);
        }
    }

    // How a pattern in a list takes of that list.
    fn binds(&mut self, p: &Held, pat: &Pat, below: Option<Use>) -> Option<Use> {
        match &pat.kind {
            PatKind::Wild | PatKind::Rest => None,
            PatKind::Bind(_, _, RefKind::Ref, None) => Some(Use::Shared),
            PatKind::Bind(_, _, RefKind::Mut, None) => Some(Use::Mut),
            PatKind::Bind(_, _, RefKind::Move, None) => below.or(Some(if self.cx.is_copy(&p.ty) { Use::Shared } else { Use::Value })),
            PatKind::Lit(_) | PatKind::Range(_, _, _) => Some(Use::Shared),
            _ => {
                self.unsure("a closure that takes a list apart");
                let inside = pat.parts().into_iter().filter_map(|x| {
                    let part = Held { ty: self.ty_of(x), ..p.clone() };
                    self.binds(&part, x, below)
                }).fold(Use::Shared, |a, b| if b > a { b } else { a });
                Some(inside)
            }
        }
    }

    fn bound(&mut self, p: &Held, pat: &Pat, below: Option<Use>) {
        match &pat.kind {
            PatKind::Bind(_, _, kind, sub) => {
                let by = match (kind, below) {
                    (RefKind::Ref, _) => Use::Shared,
                    (RefKind::Mut, _) => Use::Mut,
                    (_, Some(by)) => by,
                    _ => self.taken(p),
                };
                self.record(p.clone(), by);
                if let Some(x) = sub {
                    self.pattern(p, x, below);
                }
            }
            PatKind::Ref(x) => {
                if let Ty::Ref(t) | Ty::RefMut(t) = &p.ty {
                    let under = self.step(p, "*", *t.clone());
                    self.pattern(&under, x, None);
                }
            }
            PatKind::Or(list) => list.iter().for_each(|x| self.pattern(p, x, below)),
            _ => {}
        }
    }
}

// The fields that a tuple's patterns are for, `..` standing for any number of them.
fn in_order<'a>(items: &'a [Pat], types: &[Ty]) -> Vec<(String, Ty, &'a Pat)> {
    let rest = items.iter().position(|i| matches!(i.kind, PatKind::Rest)).unwrap_or(items.len());
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate().filter(|(i, _)| *i != rest) {
        let at = if i < rest { i } else { types.len() + i - items.len() };
        if at < types.len() {
            out.push((format!("_{}", at), types[at].clone(), item));
        }
    }
    out
}
