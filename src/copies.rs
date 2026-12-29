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
                let named = |p: &Path| p.segs[0] == "self" || f.params.iter().any(|q| matches!(&q.pat.kind, PatKind::Bind(n, _, _, _) if n.split('#').next() == p.segs[0].split('#').next()));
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
