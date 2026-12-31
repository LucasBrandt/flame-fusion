// Closures: what they capture, and how.
use super::*;
use crate::captures::{Captured, Use};

// `call` gets the closure as `&f`, and nothing is left of what it owns afterwards.
pub(super) fn using(closure: &str, call: &str) -> String {
    let at = call.rfind("&f").unwrap();
    let f = free_name("f", &format!("{} {}", &call[..at], &call[at + 2..]));
    format!("Rust.using({}) {{ |{}| {}&{}{} }}", closure, f, &call[..at], f, &call[at + 2..])
}

// A path to a field, as `part` wants it.
pub(super) fn path_text(mut path: Vec<String>) -> String {
    if path.len() == 1 { path.remove(0) } else { format!("[{}]", path.join(", ")) }
}

// A variable that a closure has its own of, or of parts of it.
pub(super) struct Taken {
    pub name: String,
    pub ty: Ty,
    pub parts: Option<(String, String)>, // the paths to those that are moved, and to those that are copied
    pub again: String, // what a clone of it would start out with
    pub all_copy: bool,
    pub spent: bool, // gone once the closure has run
    pub shares: bool, // it uses other parts of the same variable where they are
    pub vacates: bool, // something else comes there, and somebody has the address
    pub ways: String, // see `ways_to_clone`
    pub held: Vec<Ty>, // of what types these parts are
    pub notes: Vec<String>, // see `moves_at`
}

impl Taken {
    pub(super) fn whole(name: &str, ty: Ty) -> Taken {
        let plain = matches!(ty, Ty::Ref(_)) || is_int(&con_name(&ty)) || is_float(&con_name(&ty));
        let again = if plain { name.to_string() } else { format!("{}.deep_dup", name) };
        Taken { name: name.to_string(), ty, parts: None, again, all_copy: false, shares: false, spent: false, vacates: false, ways: String::new(), held: Vec::new(), notes: Vec::new() }
    }
}

impl Gen {
    // A closure is not its function: it says where it is itself.
    pub(super) fn closure_parts(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr) -> (Vec<String>, String) {
        let tracked = std::mem::replace(&mut self.tracked, false);
        let outside = std::mem::replace(&mut self.outside, self.scopes.len());
        let out = self.closure_text(e, params, body);
        self.outside = outside;
        self.tracked = tracked;
        out
    }

    pub(super) fn closure_text(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr) -> (Vec<String>, String) {
        let ret = match strip(&self.own_ty(e)) {
            Ty::Fn(_, r) => *r,
            _ => unit(),
        };
        self.rets.push(ret);
        self.scopes.push(Scope::default());
        let outer = self.find_cuts(Body::Closure(e));
        let loops = std::mem::take(&mut self.loops);
        let temps = std::mem::take(&mut self.temps);
        let mut lines = Vec::new();
        let mut names = Vec::new();
        for p in params {
            names.push(self.param(&p.pat, &mut lines));
        }
        self.closure_body = body.id;
        lines.push(self.body_of(body));
        if self.leaves_owned(body) {
            lines.push("nil".to_string());
        }
        self.temps = temps;
        self.loops = loops;
        self.rets.pop();
        lines.retain(|l| !l.is_empty());
        let text = self.close_scope(lines.join("\n"), false);
        (self.cuts, self.unseen, self.cut_from) = outer;
        (names, text)
    }

    // `|| { let guard = f(); }` returns (), but Ruby would hand out the guard, to be dropped once more.
    pub(super) fn leaves_owned(&mut self, body: &Expr) -> bool {
        let last = match &body.kind {
            ExprKind::Block(b) if b.tail.is_none() => b.stmts.last(),
            _ => None,
        };
        match last {
            Some(Stmt::Let(_, _, Some(x), _)) => {
                let t = self.own_ty(x);
                self.any_drop && self.needs_drop(&t)
            }
            _ => false,
        }
    }

    pub(super) fn lambda(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr, is_move: bool) -> String {
        let mark = self.used.len();
        let depth = self.scopes.len();
        let saved = self.saw_return;
        let (ps, text) = self.closure_parts(e, params, body);
        self.saw_return = saved;
        let list = if ps.is_empty() { "->".to_string() } else { format!("->({})", ps.join(", ")) };
        let code = format!("{} {}", list, self.closure_braces(e, "", &text));
        let taken = self.may_take_along(e, mark, depth, false);
        self.own_captures(code, mark, 0, depth, is_move, false, taken)
    }

    // Is there a variable among those noted down since `mark` for which that makes a difference? See own_captures.
    fn may_take_along(&mut self, e: &Expr, mark: usize, depth: usize, stays: bool) -> Vec<Taken> {
        // What an async closure takes along goes on to its future, which outlives the call.
        self.lends = matches!(&e.kind, ExprKind::Closure(_, body, _) if matches!(&body.kind, ExprKind::Async(_, Takes::Params)));
        self.keeps = self.keeps || !stays && self.used.len() > mark;
        if self.may_take(e, mark, depth, stays) { self.takes_along(e) } else { Vec::new() }
    }

    fn may_take(&self, e: &Expr, mark: usize, depth: usize, stays: bool) -> bool {
        let shared = !stays && self.loops.iter().any(|l| l.shares);
        let scopes = || self.scopes.iter().take(depth);
        self.used[mark..].iter().any(|n| shared || scopes().any(|s| s.drops.contains(n) || !stays && s.names.iter().any(|x| (x.is_mut || x.pinned) && x.ruby == *n))) || self.leaving.iter().any(|l| l.0 == e.id) || self.cx.edition(e.id) < 2021 || !stays && self.found.is_known("closures")
    }

    // How a clone of the closure gets its own of the parts of a variable that it has moved into it, where `deep_dup` is not it.
    fn ways_to_clone(&mut self, own: &Vec<&Captured>) -> String {
        let ways: Vec<Option<String>> = own.iter().filter(|h| !h.copy).map(|h| self.dup_parts(&self.cx.exact(&h.ty))).collect();
        if ways.iter().all(|w| w.is_none()) {
            return String::new();
        }
        format!(", ways: [{}]", ways.into_iter().map(|w| w.unwrap_or("true".to_string())).collect::<Vec<_>>().join(", "))
    }

    // The text of a closure's copies of parts of a variable, marked with where std clones the first that may be a RefCell in use.
    fn part_site(&mut self, text: String, held: &[Ty]) -> String {
        match held.iter().find(|t| clone_place(&self.cx.exact(t)).is_some()) {
            Some(t) => { let t = t.clone(); let site = self.clone_site("x.deep_dup".to_string(), &t, "core/src/clone.rs:236:5"); self.sites.at_place(&text, site[1..site.len() - 9].to_string()) }
            None => text,
        }
    }

    // What a closure or an `async` block takes along, variable by variable, in the order that it is dropped in: as they come up.
    pub(super) fn takes_along(&mut self, e: &Expr) -> Vec<Taken> {
        let held = self.cx.captured(e);
        let mut out: Vec<Taken> = Vec::new();
        let mut seen: Vec<usize> = Vec::new();
        let mut roots: Vec<usize> = Vec::new();
        walk(e, &mut |x| {
            let ExprKind::Path(p) = &x.kind else { return };
            let Some(root) = self.cx.meant.get(&x.id).copied().filter(|r| !seen.contains(r)) else { return };
            seen.push(root);
            let (own, others): (Vec<&Captured>, Vec<&Captured>) = held.iter().filter(|h| h.root == root).partition(|h| h.by == Use::Value);
            let name = if p.is_self() { Some(self.self_name.clone()) } else { self.variable(p) };
            // `match x { V(_, _) => .. }` takes nothing, and still looks at it here.
            let unused = held.iter().all(|h| h.root != root) && self.declared(&p.segs[0]).is_some_and(|(at, _)| at == root) && matches!(self.own_ty(x), Ty::Con(n, _) if n == "tuple" || self.cx.is_user(&n));
            let (Some(name), true) = (name, unused || !own.is_empty()) else { return };
            let list = |copy: bool| own.iter().filter(|h| h.copy == copy).map(|h| path_text(h.path.iter().map(|f| field_key(f)).collect())).collect::<Vec<_>>().join(", ");
            let t = self.own_ty(x);
            let vacates = !own.is_empty() && self.leaves(e.id, Some(root)) && self.can_leave(&self.exact_ty(x));
            out.push(Taken {
                vacates,
                parts: if own.iter().any(|h| h.path.is_empty()) { None } else { Some((list(false), list(true))) },
                all_copy: own.iter().all(|h| h.copy),
                shares: !others.is_empty(),
                spent: own.iter().any(|h| h.spent),
                ways: if self.found.is_known("closures") { self.ways_to_clone(&own) } else { String::new() },
                notes: self.moves_at(e.id, Some(root)),
                held: own.iter().filter(|h| !h.copy).map(|h| h.ty.clone()).collect(),
                ..Taken::whole(&name, t)
            });
            roots.push(root);
        });
        for t in out.iter().filter(|t| !t.all_copy) {
            self.keep_guard(&t.ty);
        }
        if out.len() > 1 {
            let first = |at: &usize| held.iter().position(|h| h.root == *at);
            let mut all: Vec<(usize, Taken)> = roots.into_iter().zip(out).collect();
            all.sort_by_key(|(root, _)| first(root));
            return all.into_iter().map(|(_, t)| t).collect();
        }
        out
    }

    // Is there a closure or an iterator inside, which may have some state of its own?
    pub(super) fn holds_code(&self, t: &Ty) -> bool {
        let parts = |x: &Ty| match x {
            Ty::Con(n, _) if self.cx.is_user(n) => self.cx.field_types(x),
            Ty::Con(_, args) => args.clone(),
            _ => Vec::new(),
        };
        self.remembered("code", t, &|| self.leads_to(t, &parts, &|x| matches!(x, Ty::Fn(_, _)) || is_mark(x, "Iter") || is_mark(x, "closure")))
    }

    // A `move` closure gets its own copy of what it uses; a Ruby closure would share the
    // variable. What it owns is dropped along with it.
    // (Without `move`, that is only what it uses up.) `code` names variables that were noted down from `mark` on; those of the first
    // `from` scopes stay where they are. If it `stays`, nothing changes for others before it is gone, and only destructors matter.
    pub(super) fn own_captures(&mut self, code: String, mark: usize, from: usize, depth: usize, is_move: bool, stays: bool, taken: Vec<Taken>) -> String {
        // An FnOnce from outside is used up by a call.
        let mut taken = taken;
        for n in self.used[mark..].to_vec() {
            let called = |n: &str| code.contains(&format!(".moved({}, {} = nil)", n, n)) || code.contains(&format!(".handed({}) {{ {} = nil }}", n, n));
            if let (Some(t), true) = (taken.iter_mut().find(|t| t.name == n), called(&n)) {
                t.spent = true;
            } else if !is_move && called(&n) {
                taken.push(Taken { spent: true, ..Taken::whole(&n, unit()) });
            }
        }
        let shared = self.loops.iter().any(|l| l.shares);
        let spent = taken.iter().any(|t| t.spent && !self.copied_code.contains(&t.name));
        let mut code = code;
        let mut names: Vec<String> = Vec::new();
        let mut args: Vec<String> = Vec::new();
        let mut again: Vec<String> = Vec::new();
        let (mut silent, mut differs) = (Vec::new(), false); // what a copy starts out with, if a clone is heard
        let mut guards: Vec<String> = Vec::new();
        let mut owned: Vec<String> = Vec::new();
        let mut all_copy = true;
        let all_known = self.found.is_known("closures");
        for t in taken {
            let mut n = t.name;
            if self.stateless.contains(&n) {
                continue; // a closure that holds nothing
            }
            let live = self.scopes.iter().take(depth).skip(from).any(|s| s.names.iter().any(|x| x.ruby == n));
            let drops = (!t.all_copy || n == "this") && self.scopes.iter().take(depth).skip(from).any(|s| s.drops.contains(&n));
            let is_mut = self.scopes.iter().take(depth).skip(from).any(|s| s.names.iter().any(|x| x.ruby == n && x.is_mut));
            // Dropped out here, while the closure lives on with the copy it took of some number in there.
            let is_mut = is_mut || self.scopes.iter().take(depth).any(|s| s.drops.contains(&n));
            // Two copies of a closure each have their own, be it a Cell or something whose `clone` can be noticed.
            // (Which that of a Copy type may, too, if the program wrote it.)
            let heard = !self.own_clones.is_empty() && self.clones_itself(&t.ty);
            let is_mut = is_mut || (!t.all_copy || heard) && all_known;
            // And each copy is somewhere else, if anybody asks.
            let changes = shared || is_mut || t.vacates || self.cx.low && is_move && mentions(&code, &format!("{}_at", n));
            if heard && live && !stays {
                self.stateful = true;
            }
            if stays && !drops && !t.vacates || !(live && (changes || drops) || drops && n == "this") {
                continue;
            }
            self.stateful = self.stateful || changes || drops;
            let mut plain = if heard { Some(self.copied(&n, &t.ty)) } else { None };
            let mut anew = if t.parts.is_none() && all_known && t.ty != unit() { let copy = self.dup_with(&n, &t.ty, "deep_dup"); self.clone_site(copy, &t.ty, "core/src/clone.rs:236:5") } else { t.again };
            let arg = match &t.parts {
                Some((moved, copied)) if drops || is_mut && matches!(t.ty, Ty::Con(_, _)) => {
                    let mut copies = if copied.is_empty() { String::new() } else { format!("{}copy: [{}]", if moved.is_empty() { "" } else { ", " }, copied) };
                    let part = format!("{}.part({}{})", n, moved, copies);
                    if t.shares {
                        // What it moves out of the variable is back in there while it runs, which is once.
                        let own = self.free_like(&format!("{}_own", n));
                        if let Some(shape) = self.shapes.get(&n).cloned() {
                            self.shapes.insert(own.clone(), shape);
                        }
                        if self.lends {
                            code = code.replacen('\u{5}', &format!("\u{5}{}.with_parts({}, {}) {{ ", n, own, moved), 1).replacen('\u{6}', " }\u{6}", 1);
                        } else if let (Some(from), Some(to)) = (code.find('{'), code.rfind('}')) {
                            code = format!("{}{{ {}.with_parts({}, {}) {} }}{}", &code[..from], n, own, moved, &code[from..=to], &code[to + 1..]);
                        }
                        n = own;
                    }
                    if heard && moved.is_empty() {
                        plain = Some(format!("{}.part({})", n, copies));
                        copies = format!("dup: [{}]{}", copied, t.ways);
                    }
                    anew = format!("{}.part({}{})", n, if moved.is_empty() { String::new() } else { format!("dup: [{}]{}", moved, t.ways) }, copies);
                    anew = self.part_site(anew, &t.held);
                    part
                }
                _ if t.vacates => vacate(&n, &t.ty),
                _ if drops => format!("Rust.moved({}, {} = nil)", n, n),
                // From here on the two change on their own.
                _ if is_mut && self.is_copy_object(&t.ty) => self.copied(&n, &t.ty),
                _ => n.clone(),
            };
            args.push(if t.notes.is_empty() { arg } else { format!("({}; {})", t.notes.join("; "), arg) });
            if drops {
                owned.push(n.clone());
            }
            all_copy = all_copy && t.all_copy;
            silent.push(plain.clone().unwrap_or(anew.clone()));
            differs = differs || plain.is_some();
            // Should making the next one panic: this goes, or the parts of it, or nothing, if it only leads to something.
            guards.push(match &t.parts {
                _ if !drops => format!("[-> {{ {} }}, []]", anew),
                Some((moved, _)) => format!("[-> {{ {} }}, [{}]]", anew, moved),
                None => format!("-> {{ {} }}", anew),
            });
            again.push(anew);
            names.push(n);
        }
        if self.lends {
            code = code.replacen('\u{5}', "", 1).replacen('\u{6}', "", 1);
        }
        if names.is_empty() {
            return code;
        }
        self.holds = true;
        self.eats = self.eats || spent && !owned.is_empty();
        if spent && !owned.is_empty() && !self.lends && !code.starts_with("Rust::Future") {
            // It runs once, and what is left of what it holds ends with that, however it is called.
            if let (Some(from), Some(to)) = (code.find('{'), code.rfind('}')) {
                let drops = self.drop_names(&owned).join("\n");
                let ends = format!("begin\n{}\nensure\n{}\nend", indent(code[from + 1..to].trim()), indent(&drops));
                code = format!("{}{}{}", &code[..from], braces("", &ends), &code[to + 1..]);
            }
        }
        let how = if self.lends { "lending" } else { "owning" };
        let body = if owned.is_empty() { code } else { format!("Rust.{}({}) {{ {} }}", how, code, self.drop_names(&owned).join("; ")) };
        let own_places: Vec<String> = if self.cx.low { names.iter().flat_map(|n| [format!("{}_at", n), format!("{}_box", n)]).filter(|at| mentions(&body, at)).collect() } else { Vec::new() };
        let own_places = if own_places.is_empty() { String::new() } else { format!("; {}", own_places.join(", ")) };
        if self.found.is_known("closures") {
            // Somebody clones closures. This one can say what a clone would start out with.
            let maker = if all_copy { "copy_closure" } else { "closure" };
            let again = if !owned.is_empty() && names.len() > 1 { format!("Rust.all_made({})", guards.join(", ")) } else { format!("[{}]", again.join(", ")) };
            let copy = if all_copy && differs { format!(", -> {{ [{}] }}", silent.join(", ")) } else { String::new() };
            return format!("Rust.{}({}) {{ |{}{}| [{}, -> {{ {} }}{}] }}", maker, args.join(", "), names.join(", "), own_places, body, again, copy);
        }
        format!("->({}{}) {}.({})", names.join(", "), own_places, braces("", &body), args.join(", "))
    }

    // A closure literal becomes a Ruby block, unless it returns early or owns what it captured:
    // then it has to stay a lambda.
    pub(super) fn block_arg(&mut self, e: &Expr, hollow: bool) -> (bool, String) {
        let outlived = std::mem::replace(&mut self.outlived, false);
        if let ExprKind::Closure(params, body, is_move) = &e.kind {
            let saved = self.saw_return;
            self.saw_return = false;
            let mark = self.used.len();
            let depth = self.scopes.len();
            let (ps, mut text) = self.closure_parts(e, params, body);
            if hollow && text != "nil" && !text.ends_with("\nnil") {
                text.push_str("\nnil");
            }
            let returns = self.saw_return;
            self.saw_return = saved;
            let list = if ps.is_empty() { "->".to_string() } else { format!("->({})", ps.join(", ")) };
            let code = format!("{} {}", list, self.closure_braces(e, "", &text));
            // What it uses up can stay where it is if it does not outlive the call, unless that is to be dropped then.
            let stays = !*is_move && !outlived;
            let taken = self.may_take_along(e, mark, depth, stays);
            let owned = self.own_captures(code.clone(), mark, 0, depth, *is_move, stays, taken);
            if owned != code {
                return (true, format!("&({})", owned));
            }
            if returns {
                return (true, format!("&{}", code));
            }
            return (false, format!(" {}", self.closure_braces(e, &ps.join(", "), &text)));
        }
        let f = self.val(e);
        (true, if hollow { format!("&Rust.hollow({})", f) } else { format!("&{}", atom(&f)) })
    }
}
