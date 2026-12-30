// `f(p)` for a p that is Copy: the function gets the very object instead of a copy, if nobody can change it while
// the function runs. (Whatever the function keeps of it, or changes, it copies itself.)
use crate::ast::*;
use crate::codegen::{is_comparison, walk_binds, Gen};
use crate::infer::*;
use std::collections::{HashMap, HashSet};

// The variable and the fields that a place is made of, unless something has to be worked out on the way.
fn steps(e: &Expr) -> Option<Vec<&str>> {
    match &e.kind {
        ExprKind::Path(p) if p.segs.len() == 1 => Some(vec![&p.segs[0]]),
        ExprKind::Field(a, name) => {
            let mut all = steps(a)?;
            all.push(name);
            Some(all)
        }
        ExprKind::Unary(op, a) if op == "*" => steps(a),
        _ => None,
    }
}

fn root(e: &Expr) -> Option<&str> {
    match &base(e).kind {
        ExprKind::Path(p) if p.segs.len() == 1 => Some(&p.segs[0]),
        _ => None,
    }
}

// What this is a part of.
fn base(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Index(a, _) | ExprKind::Field(a, _) => base(a),
        ExprKind::Unary(op, a) if op == "*" => base(a),
        _ => e,
    }
}

// Two places that have nothing in common.
fn apart(a: &Expr, b: &Expr) -> bool {
    if let (Some(x), Some(y)) = (root(a), root(b)) {
        if x != y {
            return true;
        }
    }
    match (steps(a), steps(b)) {
        (Some(x), Some(y)) => x.iter().zip(&y).any(|(x, y)| x != y),
        _ => false,
    }
}

// Where variables are bound and mentioned in a function, by name.
#[derive(Default)]
struct Mentions {
    bound: HashMap<String, Vec<usize>>, // the patterns
    used: HashMap<String, Vec<usize>>,  // the expressions
    again: HashMap<usize, usize>, // the innermost loop or closure around these
}

impl Mentions {
    fn binds(&mut self, p: &Pat) {
        walk_binds(p, &mut |b, name| self.bound.entry(name.to_string()).or_default().push(b.id));
    }

    fn lets(&mut self, b: &Block) {
        for s in &b.stmts {
            if let Stmt::Let(p, _, _, _) = s {
                self.binds(p);
            }
        }
    }

    fn note(&mut self, x: &Expr) {
        each_block(x, &mut |b| self.lets(b));
        each_pattern(x, &mut |p| self.binds(p));
        if let ExprKind::Path(p) = &x.kind {
            if p.segs.len() == 1 {
                self.used.entry(p.segs[0].clone()).or_default().push(x.id);
            }
        }
        // A guard only looks: if it says no, the next pattern gets what there was.
        if let ExprKind::Match(_, arms) = &x.kind {
            for g in arms.iter().filter_map(|a| a.guard.as_ref()) {
                walk(g, &mut |y| { self.again.insert(y.id, g.id); });
            }
        }
        // (Those further inside come later, and then it is them.)
        if matches!(&x.kind, ExprKind::Closure(_, _, _) | ExprKind::Loop(_, _) | ExprKind::While(_, _, _) | ExprKind::For(_, _, _, _) | ExprKind::Async(_, _) | ExprKind::Repeat(_, _, _) | ExprKind::Macro(_, _)) {
            walk(x, &mut |y| {
                self.again.insert(y.id, x.id);
                each_pattern(y, &mut |p| walk_binds(p, &mut |b, _| { self.again.insert(b.id, x.id); }));
                each_block(y, &mut |b| for s in &b.stmts {
                    if let Stmt::Let(p, _, _, _) = s {
                        walk_binds(p, &mut |b, _| { self.again.insert(b.id, x.id); });
                    }
                });
            });
        }
    }

    // The mentions that are the only ones, and what they mention.
    fn single(&self) -> HashMap<usize, usize> {
        let mut out = HashMap::new();
        for (name, used) in &self.used {
            if let ([e], Some([at])) = (used.as_slice(), self.bound.get(name).map(|b| b.as_slice())) {
                if self.again.get(e) == self.again.get(at) {
                    out.insert(*e, *at);
                }
            }
        }
        out
    }
}

fn each_block(x: &Expr, f: &mut dyn FnMut(&Block)) {
    match &x.kind {
        ExprKind::Block(b) | ExprKind::Async(b, _) | ExprKind::Labeled(_, b) | ExprKind::Loop(_, b) | ExprKind::While(_, _, b) | ExprKind::For(_, _, _, b) | ExprKind::If(_, b, _) => f(b),
        _ => {}
    }
}

fn each_pattern(x: &Expr, f: &mut dyn FnMut(&Pat)) {
    match &x.kind {
        ExprKind::Let(p, _) | ExprKind::For(_, p, _, _) => f(p),
        ExprKind::Match(_, arms) => arms.iter().for_each(|a| f(&a.pat)),
        ExprKind::Closure(params, _, _) => params.iter().for_each(|p| f(&p.pat)),
        _ => {}
    }
}

impl Gen {
    // The places that this very expression changes, or lends to somebody who may: `x.a[0] += 1`, `&mut x`, `x.push(1)`.
    fn changes(&self, x: &Expr, found: &mut dyn FnMut(&Expr)) {
        match &x.kind {
            ExprKind::Ref(true, a) => found(a),
            // (`(x[0], y) = ..`: all that is mentioned there.)
            ExprKind::Assign(_, to, _) => walk(to, found),
            ExprKind::Method(a, _, _, _) if self.cx.res.get(&x.id).is_some_and(|r| self.cx.sigs[r.callee.sig].self_kind == SelfKind::Mut) => found(a),
            ExprKind::Match(a, arms) if arms.iter().any(|arm| self.binds_mut(&arm.pat)) => found(a),
            ExprKind::Let(p, a) if self.binds_mut(p) => found(a),
            _ => {}
        }
    }

    pub fn changed_in(&self, x: &Expr, found: &mut dyn FnMut(&str)) {
        self.changes(x, &mut |a| if let Some(name) = root(a) { found(name) });
    }

    // Is this mention of a constant one where nobody can change what it gives, nor keep it? Then it need not be a value of its own.
    pub fn only_looked_at(&self, e: &Expr) -> bool {
        if self.looks.borrow().0 != self.fn_count {
            let (mut seen, mut changed) = (HashSet::new(), HashSet::new());
            let moves = |p: &Pat| p.has(&|b| matches!(b.kind, PatKind::Bind(_, _, RefKind::Move, _)) && !self.cx.ref_binds.contains_key(&b.id) && !self.cx.is_copy(&self.cx.full(&self.cx.types[b.id])));
            if let Some(b) = self.in_const.as_deref().or(self.cx.defs[self.def_sig].body.as_ref()) {
                walk_block(b, &mut |x| {
                    let looked: Vec<&Expr> = match &x.kind {
                        ExprKind::Ref(false, a) => vec![a],
                        ExprKind::Binary(_, a, b) if is_comparison(x) => vec![a, b],
                        ExprKind::Format(pieces) => pieces.iter().filter_map(|p| p.arg.as_ref()).collect(),
                        ExprKind::Index(a, _) | ExprKind::Field(a, _) if self.cx.is_copy(&self.own_ty(x)) => vec![a],
                        ExprKind::Method(a, _, _, _) if self.cx.res.get(&x.id).is_some_and(|r| self.cx.sigs[r.callee.sig].self_kind == SelfKind::Shared) => vec![a],
                        ExprKind::Match(a, arms) if !arms.iter().any(|arm| moves(&arm.pat)) => vec![a],
                        ExprKind::Let(p, a) if !moves(p) => vec![a],
                        _ => Vec::new(),
                    };
                    seen.extend(looked.into_iter().map(|a| base(a).id));
                    self.changes(x, &mut |a| { changed.insert(base(a).id); });
                });
            }
            seen.retain(|id| !changed.contains(id));
            *self.looks.borrow_mut() = (self.fn_count, seen);
        }
        self.looks.borrow().1.contains(&e.id)
    }

    // Is this the only mention of a variable that has its value to itself, where that is run once for each time that the variable
    // gets one? Then nobody is left to tell the two apart, and it can go as it is.
    pub fn is_last_use(&self, e: &Expr) -> bool {
        if self.owners.is_empty() || !matches!(&e.kind, ExprKind::Path(p) if p.segs.len() == 1) {
            return false;
        }
        if self.single.borrow().0 != self.fn_count {
            let f = &self.cx.defs[self.def_sig];
            let mut found = Mentions::default();
            f.params.iter().for_each(|p| found.binds(&p.pat));
            if let Some(b) = self.in_const.as_deref().or(f.body.as_ref()) {
                found.lets(b);
                walk_block(b, &mut |x| found.note(x));
            }
            *self.single.borrow_mut() = (self.fn_count, found.single());
        }
        self.single.borrow().1.get(&e.id).is_some_and(|at| self.owners.contains(at))
    }

    // Something that would be copied to be given away.
    pub fn is_copied(&self, e: &Expr) -> bool {
        self.is_place(e) && self.is_copy_object(&self.own_ty(e))
    }

    // Notes which of these arguments the call can have as they are. `changed` is what a `&mut self` stands for.
    pub fn lend_copies(&mut self, c: &Callee, args: &[&Expr], changed: Option<&Expr>) {
        let sig = &self.cx.sigs[c.sig];
        if !sig.user || !sig.has_body || (sig.self_kind == SelfKind::Mut) != changed.is_some() || !args.iter().any(|a| self.is_copied(a)) {
            return;
        }
        // Where things have addresses, nobody may ask for one.
        if !self.keeps_nothing(c.sig) || self.cx.low && !self.only_reads(c.sig) || args.iter().any(|a| !matches!(&a.kind, ExprKind::Closure(_, _, _)) && !self.cx.is_copy(&self.own_ty(a)) || self.disturbs(a) || self.may_change(a)) {
            return;
        }
        for a in args {
            if self.is_copied(a) && !self.is_global(a) && changed.is_none_or(|x| apart(x, a)) {
                self.lent.insert(a.id);
            }
        }
    }

    // Are its parameters only there for what is in them, `p.x` or `p[0]`?
    fn only_reads(&mut self, sig: usize) -> bool {
        if let Some(known) = self.readers.get(&sig) {
            return *known;
        }
        let f = std::rc::Rc::clone(&self.cx.defs[sig]);
        if self.takers.is_empty() {
            for s in self.cx.sigs.iter().filter(|s| s.self_kind != SelfKind::Static) {
                *self.takers.entry(s.name.clone()).or_insert(true) &= s.self_kind == SelfKind::Value;
            }
        }
        let mut names: Vec<&str> = f.params.iter().filter_map(|p| if let PatKind::Bind(n, _, _, _) = &p.pat.kind { Some(n.as_str()) } else { None }).collect();
        if f.self_kind == SelfKind::Value {
            names.push("self");
        }
        let is = |e: &Expr| matches!(&e.kind, ExprKind::Path(p) if p.segs.len() == 1 && names.contains(&p.segs[0].split('#').next().unwrap_or("")));
        let (mut all, mut read) = (0, 0);
        if let Some(b) = &f.body {
            walk_block(b, &mut |x| {
                all += is(x) as usize;
                read += match &x.kind {
                    ExprKind::Field(a, _) | ExprKind::Index(a, _) | ExprKind::Cast(a, _) => is(a) as usize,
                    ExprKind::Binary(_, a, b) => is(a) as usize + is(b) as usize,
                    ExprKind::Call(f, args) => args.iter().filter(|a| is(a)).count() + is(f) as usize,
                    // (`p.into()` copies p, or gives it away.)
                    ExprKind::Method(a, name, _, args) => args.iter().filter(|a| is(a)).count() + (is(a) && *self.takers.get(name).unwrap_or(&false)) as usize,
                    _ => 0,
                };
            });
        }
        self.readers.insert(sig, all == read);
        all == read
    }

    // A function that puts its arguments in no closure, nor in a future.
    fn keeps_nothing(&mut self, sig: usize) -> bool {
        if let Some(known) = self.keepers.get(&sig) {
            return *known;
        }
        let f = std::rc::Rc::clone(&self.cx.defs[sig]);
        let mut fine = !f.is_async && f.params.iter().all(|p| matches!(p.pat.kind, PatKind::Bind(_, _, RefKind::Move, None) | PatKind::Wild));
        match &f.body {
            Some(b) => {
                let named = |p: &Path| p.is_self() || f.params.iter().any(|q| matches!(&q.pat.kind, PatKind::Bind(n, _, _, _) if n.split('#').next() == p.segs[0].split('#').next()));
                walk_block(b, &mut |x| match &x.kind {
                    ExprKind::Closure(_, body, _) => walk(body, &mut |x| fine = fine && !matches!(&x.kind, ExprKind::Path(p) if named(p)) && !matches!(&x.kind, ExprKind::Macro(_, _) | ExprKind::Format(_))),
                    ExprKind::Async(_, _) => fine = false,
                    _ => {}
                });
            }
            None => fine = false,
        }
        self.keepers.insert(sig, fine);
        fine
    }
}
