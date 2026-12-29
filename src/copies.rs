// `f(p)` for a p that is Copy: the function gets the very object instead of a copy, if nobody can change it while
// the function runs. (Whatever the function keeps of it, or changes, it copies itself.)
use crate::ast::*;
use crate::codegen::Gen;
use crate::infer::*;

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
    match &e.kind {
        ExprKind::Index(a, _) | ExprKind::Field(a, _) => root(a),
        ExprKind::Unary(op, a) if op == "*" => root(a),
        ExprKind::Path(p) if p.segs.len() == 1 => Some(&p.segs[0]),
        _ => None,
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

impl Gen {
    // Notes which of these arguments the call can have as they are. `changed` is what a `&mut self` stands for.
    pub fn lend_copies(&mut self, c: &Callee, args: &[&Expr], changed: Option<&Expr>) {
        let sig = &self.cx.sigs[c.sig];
        if self.cx.low || !sig.user || !sig.has_body || (sig.self_kind == SelfKind::Mut) != changed.is_some() || !args.iter().any(|a| self.is_place(a) && self.is_copy_object(&self.own_ty(a))) {
            return;
        }
        if !self.keeps_nothing(c.sig) || args.iter().any(|a| !self.cx.is_copy(&self.own_ty(a)) || self.disturbs(a) || self.may_change(a)) {
            return;
        }
        for a in args {
            if self.is_place(a) && self.is_copy_object(&self.own_ty(a)) && !self.is_global(a) && changed.is_none_or(|x| apart(x, a)) {
                self.lent.insert(a.id);
            }
        }
    }

    // A function that has no closure to put its arguments in, nor a future.
    fn keeps_nothing(&mut self, sig: usize) -> bool {
        if let Some(known) = self.keepers.get(&sig) {
            return *known;
        }
        let f = std::rc::Rc::clone(&self.cx.defs[sig]);
        let mut fine = !f.is_async && f.params.iter().all(|p| matches!(p.pat.kind, PatKind::Bind(_, _, RefKind::Move, None) | PatKind::Wild));
        match &f.body {
            Some(b) => walk_block(b, &mut |x| fine = fine && !matches!(&x.kind, ExprKind::Closure(_, _, _) | ExprKind::Async(_, _))),
            None => fine = false,
        }
        self.keepers.insert(sig, fine);
        fine
    }
}
