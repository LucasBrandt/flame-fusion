// Constants that types are made of are worked out as they stand, without types: see src/consteval.rs. What the type parameters of
// a function called in there are, only the checker knows, as in `[u8; size_of_result(make)]`. That cannot be asked while something
// else is being checked. So whoever has to know writes down which body it is, and the program is compiled once more, with
// the types of that body worked out before anything else.
use std::sync::atomic::Ordering;

use super::*;

pub struct Unsaid; // what the compiler unwinds with then

#[derive(Clone)]
pub enum Asked {
    Expr(Expr, String), // a length, a const argument, a discriminant, and its type if that is known
    Const(String, Option<ConstAt>),
    Fn(usize), // counted from the program's first one: there can be more of std's the next time
}

#[derive(Clone)]
pub struct Wanted {
    pub key: String,
    pub what: Asked,
    pub env: HashMap<String, Ty>,
    pub moved: usize, // how often something else turned out to need it first
    pub needed: bool, // or it only might be
    pub failed: bool,
}

impl Cx {
    // Starts over with this one among those that are worked out first, before the one at hand if that is another of them. Comes back if
    // that has been tried: nobody knows then, or it needs itself.
    pub fn ask(&self, mut w: Wanted) {
        let mut list = self.unsaid_in.borrow_mut();
        let at = list.iter().position(|x| x.key == w.key);
        if self.noting.get() {
            if at.is_none() {
                list.push(Wanted { needed: false, ..w });
            }
            return;
        }
        if let Some(at) = at {
            let had = &list[at];
            if !had.failed && (at <= self.unsaid_at || had.moved > list.len()) {
                return;
            }
            w.moved = had.moved + 1;
            list.remove(at);
        }
        let at = self.unsaid_at.min(list.len());
        list.insert(at, w);
        drop(list);
        std::panic::resume_unwind(Box::new(Unsaid));
    }

    // Where one of these is, there are more, and to compile once more for each would take long: so all lengths are tried.
    pub fn infer_wanted(&mut self) {
        if self.unsaid_in.borrow().is_empty() {
            return;
        }
        // Those that impls are for come first: `impl Tr for [u8; size_of_result(make)]`.
        let rest = self.unsaid_in.take();
        self.note(|cx| cx.name_constants(false));
        self.unsaid_in.borrow_mut().retain(|w| !rest.iter().any(|x| x.key == w.key));
        self.unsaid_in.borrow_mut().extend(rest);
        let mut at = 0;
        while at < self.unsaid_in.borrow().len() {
            let w = self.unsaid_in.borrow()[at].clone();
            self.unsaid_at = at;
            if w.needed {
                self.infer_one(&w);
            } else if !w.failed && !tried(|| self.infer_one(&w)) {
                // Whatever that left behind goes with this attempt.
                self.unsaid_in.borrow_mut()[at].failed = true;
                std::panic::resume_unwind(Box::new(Unsaid));
            }
            self.note(|cx| cx.name_constants(false));
            at += 1;
            if at == self.unsaid_in.borrow().len() {
                self.env = HashMap::new();
                self.note(|cx| for e in cx.lengths.iter().filter(|e| !is_lib_line(e.line) && !is_about_self(e)) {
                    tried(|| cx.constant_if_plain(e, true));
                });
            }
        }
        self.unsaid_at = usize::MAX;
    }

    // What `f` finds unsaid only goes on the list.
    fn note<F: FnOnce(&mut Cx)>(&mut self, f: F) {
        self.noting.set(true);
        f(self);
        self.noting.set(false);
        self.gave_up.set(false);
    }

    fn infer_one(&mut self, w: &Wanted) {
        let mut said = true;
        match &w.what {
            Asked::Fn(nth) => {
                let id = self.own_from + nth;
                let args = self.sigs[id].generics.iter().map(|g| w.env.get(g).cloned().unwrap_or(con("_"))).collect();
                self.infer_fn(&Callee { sig: id, args, self_ty: w.env.get("Self").cloned().unwrap_or(unit()) });
                if let Some(b) = &Rc::clone(&self.defs[id]).body {
                    self.note_closures(b);
                }
            }
            Asked::Const(name, at) => {
                self.enter_const(name, &w.env, at.as_ref());
                let (value, ty) = (self.const_vals[name].clone(), self.consts[name].clone());
                self.infer_const(&value, &subst(&ty, &w.env));
                self.note_closures(&Block { stmts: Vec::new(), tail: Some(Box::new(value)) });
            }
            Asked::Expr(e, ty) => {
                self.enter_const("", &w.env, None);
                if ty.is_empty() {
                    self.clear();
                    self.in_lib = is_lib_line(e.line);
                    let t = self.infer(e);
                    self.solve_pending();
                    // `Grid<{ same(5) }>`: whether that is a u8 or a usize, the parameter of Grid would say.
                    said = !matches!(self.shallow(&t), Ty::Var(_));
                    self.settle();
                    self.untag_env();
                } else {
                    self.infer_const(e, &con(ty));
                }
                self.note_closures(&Block { stmts: Vec::new(), tail: Some(Box::new(e.clone())) });
            }
        }
        if said {
            self.note_calls(w.key.clone());
        }
    }

    // What has been found out about all calls in the body at hand.
    fn note_calls(&mut self, key: String) {
        let mut found = HashMap::new();
        for (at, c) in self.calls.iter().chain(self.res.iter().map(|(at, r)| (at, &r.callee))) {
            if !c.args.iter().chain([&c.self_ty]).any(|t| self.is_unsettled(&self.resolved(t))) {
                let args = c.args.iter().map(|t| untag(&self.exact(t))).collect();
                found.insert(*at, Callee { sig: c.sig, args, self_ty: untag(&self.exact(&c.self_ty)) });
            }
        }
        self.said.insert(key, found);
    }

    // The `n` of an `[x; n]` in the body at hand, whose types are known here.
    pub(super) fn count(&mut self, n: &Expr) -> i128 {
        let key = if self.said.is_empty() { String::new() } else { n.id.to_string() };
        self.said.remove(&key); // that was in another instance
        if let Some(count) = self.constant_if_plain(n, false) {
            return count;
        }
        self.solve_pending();
        self.note_calls(n.id.to_string());
        self.eval(n)
    }
}

fn tried<T, F: FnOnce() -> T>(f: F) -> bool {
    let before = KEEP_GOING.swap(true, Ordering::Relaxed);
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    KEEP_GOING.store(before, Ordering::Relaxed);
    match done {
        Err(why) if !why.is::<String>() => std::panic::resume_unwind(why),
        done => done.is_ok(),
    }
}

// Whose `Self` that would be, nobody says here.
pub(super) fn is_about_self(e: &Expr) -> bool {
    let mut found = false;
    let is_self = |t: &Ty| has_inside(t, &|x| is_con(x, "Self"));
    walk(e, &mut |x| {
        if let ExprKind::Path(p) = &x.kind {
            found = found || p.canon.iter().any(|s| s == "Self") || p.owner.iter().chain(&p.gens).chain(&p.owner_gens).any(is_self);
        }
    });
    found
}
