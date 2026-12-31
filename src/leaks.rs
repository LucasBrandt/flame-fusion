// What rustc leaves where it is, although it would have to be dropped: whatever got into a variable through a raw pointer while rustc took
// that part of the variable for empty. It does so for a part that has been moved away, and for what only another variant has, once a pattern
// has asked which one it is (compiler/rustc_mir_dataflow/src/impls/initialized.rs, `on_all_inactive_variants`). A `&mut` to the
// variable makes it forget what it knew. In a program without `unsafe` nobody can tell, and none of this is done.
//
// This goes with the walk in src/cuts.rs, a second time: in what may be gone, a path that begins with a `+` is a part that may be there.
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::captures::*;
use crate::cuts::*;
use crate::infer::*;

#[derive(Default)]
pub struct Known {
    paths: Vec<(usize, Vec<Step>, Ty)>, // the parts that something is moved out of anywhere, and all that those are in
    thrown: HashMap<usize, HashSet<Part>>, // when a panic came by
    waits: bool, // is there something without a name to be dropped by whoever leaves here?
}

// A part that may be left where it is.
pub struct Leak {
    pub root: usize,
    pub steps: Vec<Step>,
    pub ty: Ty,
    pub ends: bool, // when its block comes to its end
    pub panics: bool, // when that ends with a panic
    pub others: Vec<usize>, // the ways out of there for which it is not as with `ends`
    pub assigned: Vec<Renewal>,
    pub flag: String, // as for a `Cut`
    pub moves: Vec<usize>, // where it is moved out, if only running can tell whether it came by there: rustc has a flag for it, too
    pub moved: String, // the variable that is that flag
}

// Where something new comes to such a part, or to what it is in.
pub struct Renewal {
    pub id: usize,
    pub depth: usize, // how many of the steps lead there
    pub left: bool, // is the part taken for empty there?
}

impl Known {
    pub fn of(paths: Vec<(usize, Vec<Step>, Ty)>) -> Known {
        Known { paths, ..Known::default() }
    }
}

fn sign(mark: &str, path: &[String]) -> Vec<String> {
    let mut out = vec![mark.to_string()];
    out.extend(path.iter().cloned());
    out
}

pub fn is_sign(path: &[String]) -> bool {
    path.first().is_some_and(|s| s == "+" || s == "&")
}

impl Flow {
    // The parts that could be taken for empty by mistake: of variables that somebody else may write to.
    pub fn doubtful(&self, cx: &Cx) -> Vec<(usize, Vec<Step>, Ty)> {
        let mut out: Vec<(usize, Vec<Step>, Ty)> = Vec::new();
        for (root, steps, ty) in self.parts.iter().filter(|(root, _, _)| self.reached.contains(root)) {
            for k in 0..steps.len() {
                // (rustc knows no parts that nobody has to drop.)
                let of = steps.get(k + 1).map_or(ty, |s| &s.of);
                if !cx.has_drop_glue(of, 0) {
                    break;
                }
                let part = (*root, steps[..k + 1].to_vec(), of.clone());
                if !out.iter().any(|(r, s, _)| r == root && names(s) == names(&part.1)) {
                    out.push(part);
                }
            }
        }
        out
    }

    pub fn leaks(&self) -> Vec<Leak> {
        let Some(known) = &self.known else { return Vec::new() };
        let mut out = Vec::new();
        for (root, steps, ty) in &known.paths {
            let path = names(steps);
            if path[path.len() - 1].starts_with('@') {
                continue; // what of a variant is moved nowhere goes with the whole
            }
            let is_left = |now: &HashSet<Part>| {
                let dead = |p: &[String]| !known.paths.iter().any(|(r, s, _)| r == root && names(s).starts_with(p) && now.contains(&(*root, sign("+", &names(s)))));
                now.contains(&(*root, sign("&", &[]))) && now.contains(&(*root, sign("+", &[]))) && dead(&path) && !(1..path.len()).any(|k| !path[k - 1].starts_with('@') && dead(&path[..k]))
            };
            // Moved out on one way here, and there on another.
            let is_open = |now: &HashSet<Part>| now.contains(&(*root, sign("&", &[]))) && now.contains(&(*root, sign("+", &[]))) && now.contains(&(*root, path.clone())) && !is_left(now);
            let ways: Vec<&Exit> = self.exits.iter().filter(|x| x.over.contains(root)).collect();
            let gone = |to: (usize, bool)| {
                let mut all = HashSet::new();
                ways.iter().filter(|x| x.to == to).for_each(|x| all.extend(x.gone.iter().filter(|(r, _)| r == root).cloned()));
                all
            };
            let open = |to: (usize, bool)| is_left(&gone(to));
            let ends = match self.ends.get(root) {
                Some(now) => is_left(now),
                None => ways.first().is_some_and(|x| open(x.to)),
            };
            let others: Vec<usize> = ways.iter().filter(|x| open(x.to) != ends).map(|x| x.id).collect();
            let panics = known.thrown.get(root).map_or(ends, |now| is_left(now));
            // (The same place may have been passed several times, in a loop.)
            let mut assigned: Vec<Renewal> = Vec::new();
            let mut moves: Vec<usize> = self.moves.iter().filter(|(_, (r, p))| r == root && *p == path).map(|m| m.0).collect();
            let mut varies = self.ends.get(root).is_some_and(|now| is_open(now)) || known.thrown.get(root).is_some_and(|now| is_open(now)) || !moves.is_empty() && ways.iter().any(|x| is_open(&gone(x.to)));
            for (id, (r, to), _) in &self.assigned {
                if r == root && path.starts_with(to) && !assigned.iter().any(|a| a.id == *id && a.depth == to.len()) {
                    let mut all = HashSet::new();
                    self.assigned.iter().filter(|a| a.0 == *id && a.1.0 == *r).for_each(|a| all.extend(a.2.iter().cloned()));
                    varies = varies || is_open(&all);
                    assigned.push(Renewal { id: *id, depth: to.len(), left: is_left(&all) });
                }
            }
            if !varies {
                moves.clear();
            }
            if moves.is_empty() {
                assigned.retain(|a| a.left && a.depth < path.len());
            }
            if ends || panics || !others.is_empty() || !assigned.is_empty() || !moves.is_empty() {
                out.push(Leak { root: *root, steps: steps.clone(), ty: ty.clone(), ends, panics, others, assigned, flag: String::new(), moves, moved: String::new() });
            }
        }
        out
    }
}

// All of this does nothing if there is nothing `known`.
impl Finder<'_> {
    pub fn knows(&self) -> bool {
        self.flow.as_ref().is_some_and(|f| f.known.is_some())
    }

    // Is there a T in it that here stands for something Copy, while rustc makes one of all of them and does not know that?
    pub fn is_open(&self, p: &Pat) -> bool {
        self.flow.is_some() && self.is_unknown(&self.cx.types[p.id])
    }

    fn is_unknown(&self, t: &Ty) -> bool {
        match t {
            Ty::Tag(name, _) => !self.cx.promises(name).iter().any(|b| con_name(b) == "Copy"),
            Ty::Con(n, args) => n != "*ptr" && args.iter().any(|a| self.is_unknown(a)),
            _ => false,
        }
    }

    // What rustc keeps an account of, because something is moved out of it there: of whatever has to be dropped, that is, and of everything
    // that is `open`.
    pub fn takes_part(&mut self, p: &Held, open: bool) {
        let steps = p.owned();
        if p.cut || steps.is_empty() || self.trying() || self.knows() {
            return;
        }
        let types = (1..steps.len()).map(|k| &steps[k].of).chain([&p.ty]);
        let keep = if open { steps.len() } else { types.take_while(|t| self.cx.has_drop_glue(&self.cx.exact(t), 0)).count() };
        let Some(f) = self.flow.as_mut().filter(|_| keep > 0) else { return };
        let ty = steps.get(keep).map_or(&p.ty, |s| &s.of).clone();
        f.parts.push((p.root, steps[..keep].to_vec(), ty));
    }

    // The same for a T that is only copied here.
    pub fn opens(&mut self, p: &Held) {
        if self.trying() {
            return;
        }
        self.takes_part(p, true);
        if let Some(Some(now)) = self.flow.as_mut().filter(|_| !p.cut && !p.behind()).map(|f| &mut f.now) {
            Rc::make_mut(now).insert((p.root, names(&p.owned())));
        }
    }

    // Does rustc think that something is dropped when `p` gets something else?
    pub fn is_full(&self, p: &Expr) -> bool {
        let Some(f) = self.flow.as_ref().filter(|f| f.known.is_some()) else { return false };
        let known = |root: &usize| f.now.as_ref().is_some_and(|now| now.iter().any(|(r, p)| r == root && p.first().is_some_and(|s| s == "+")));
        self.cx.has_drop_glue(&self.ty(p), 0) && (!matches!(p.kind, ExprKind::Path(_)) || self.cx.meant.get(&p.id).is_none_or(|root| known(root)))
    }

    // Something comes to `path` of a variable, or somebody may put something there.
    pub fn there(&mut self, root: usize, path: &[String]) {
        let Some(f) = &mut self.flow else { return };
        if let (Some(known), Some(now)) = (&f.known, &mut f.now) {
            let now = Rc::make_mut(now);
            if path.is_empty() {
                now.insert((root, sign("+", &[])));
            }
            now.extend(known.paths.iter().filter(|(r, _, _)| *r == root).map(|(_, s, _)| names(s)).filter(|p| p.starts_with(path)).map(|p| (root, sign("+", &p))));
        }
    }

    // And there it is not any more, nor anything in it.
    pub fn not_there(&mut self, root: usize, path: &[String]) {
        let Some(f) = &mut self.flow else { return };
        if let (Some(_), Some(now)) = (&f.known, &mut f.now) {
            Rc::make_mut(now).retain(|(r, p)| *r != root || p.first().is_none_or(|s| s != "+") || !p[1..].starts_with(path));
        }
    }

    // `&mut p`, written or not
    pub fn reached(&mut self, p: &Held) {
        if p.behind() {
            return;
        }
        let Some(f) = &mut self.flow else { return };
        f.reached.insert(p.root);
        if f.known.is_none() {
            return;
        }
        if let Some(now) = &mut f.now {
            Rc::make_mut(now).insert((p.root, sign("&", &[])));
        }
        if !p.cut {
            self.there(p.root, &names(&p.owned()));
        }
    }

    // The variables of a pattern have something in them.
    pub fn filled(&mut self, p: &Pat) {
        if !self.knows() {
            return;
        }
        if matches!(p.kind, PatKind::Bind(_, _, _, _)) {
            self.there(p.id, &[]);
        }
        p.parts().into_iter().for_each(|x| self.filled(x));
    }

    // A panic may come from here.
    pub fn throws(&mut self) {
        let live = self.depth();
        self.throws_past(live);
    }

    // The same, where only the outer variables are left.
    pub fn throws_past(&mut self, live: usize) {
        let Some(f) = &mut self.flow else { return };
        let (Some(known), Some(now)) = (&mut f.known, &f.now) else { return };
        for (root, _, _) in known.paths.iter().filter(|(r, _, _)| f.live[..live].contains(r)) {
            known.thrown.entry(*root).or_default().extend(now.iter().filter(|(r, _)| r == root).cloned());
        }
    }

    // A statement, or whatever else drops what it has made and nobody has taken. What to drop may panic, and that comes after everything
    // else in there. Better one panic too many here than one too few: what is there in none of them is not dropped.
    pub fn within(&mut self, e: &Expr, kept: bool, run: &mut dyn FnMut(&mut Self)) {
        if !self.knows() {
            return run(self);
        }
        let litters = self.litters(e, kept);
        let before = self.waits(litters || self.has_waiting(e));
        run(self);
        if litters {
            self.throws();
        }
        self.waits_as(before);
    }

    // A condition: what it makes goes with it, whether it holds or not, or with what follows. That goes for the list of a `for`, too.
    pub fn ending(&mut self, c: &Expr) -> Gone {
        let no = self.condition(c);
        if self.knows() && self.litters(c, true) {
            let yes = self.go_on(no.clone());
            self.throws();
            self.go_on(yes);
            self.throws();
        }
        no
    }

    pub fn ended(&mut self, c: &Expr) {
        if self.knows() && self.litters(c, false) {
            self.throws();
        }
    }

    pub fn waits_for(&mut self, c: &Expr) -> bool {
        let more = self.knows() && self.litters(c, false);
        self.waits(more)
    }

    // => how that was before. It stays so for all that is inside.
    pub fn waits(&mut self, more: bool) -> bool {
        let Some(known) = self.flow.as_mut().and_then(|f| f.known.as_mut()) else { return false };
        let before = known.waits;
        known.waits = more || before;
        before
    }

    pub fn waits_as(&mut self, before: bool) {
        if let Some(known) = self.flow.as_mut().and_then(|f| f.known.as_mut()) {
            known.waits = before;
        }
    }

    fn is_droppable(&self, e: &Expr) -> bool {
        self.cx.types.get(e.id).is_some_and(|t| self.cx.has_drop_glue(&self.cx.exact(t), 0))
    }

    // Does `e` make something that has to be dropped after it? (`kept`: somebody takes its value.)
    pub fn litters(&self, e: &Expr, kept: bool) -> bool {
        let old = self.cx.edition(e.id) < 2024;
        let loose = |x: &Expr| self.litters(x, false);
        let taken = |x: &Expr| self.litters(x, true);
        let tail = |b: &Block| old && b.tail.as_ref().is_some_and(|x| self.litters(x, kept));
        if !kept && !is_place(e) && self.is_droppable(e) {
            return true;
        }
        match &e.kind {
            ExprKind::Ref(_, x) | ExprKind::Field(x, _) | ExprKind::Let(_, x) | ExprKind::Await(x) => loose(x),
            ExprKind::Unary(op, x) if op == "*" => loose(x),
            ExprKind::Unary(_, x) | ExprKind::Cast(x, _) | ExprKind::Try(x) | ExprKind::Repeat(x, _, _) => taken(x),
            ExprKind::Index(x, i) => loose(x) || taken(i),
            ExprKind::Binary(op, a, b) if compares(op) => loose(a) || loose(b),
            ExprKind::Binary(_, a, b) => taken(a) || taken(b),
            ExprKind::Assign(op, p, x) => loose(p) || self.litters(x, op != "=" || !matches!(&p.kind, ExprKind::Path(p) if p.segs[0] == "_")),
            ExprKind::Call(f, args) => loose(f) || args.iter().any(taken),
            ExprKind::Method(x, _, _, args) => {
                let by_value = self.cx.res.get(&e.id).is_some_and(|r| r.chain.len() == 1 && self.cx.sigs[r.callee.sig].self_kind == SelfKind::Value);
                self.litters(x, by_value) || args.iter().any(taken)
            }
            ExprKind::Range(a, b, _) => a.iter().chain(b).any(|x| taken(x)),
            ExprKind::If(c, then, els) => loose(c) || tail(then) || old && els.as_ref().is_some_and(|x| self.litters(x, kept)),
            ExprKind::Match(x, _) => loose(x),
            ExprKind::Block(b) | ExprKind::Labeled(_, b) => tail(b),
            ExprKind::Tuple(list) | ExprKind::Array(list, _) => list.iter().any(taken),
            ExprKind::Struct(_, fields, base) => fields.iter().any(|f| taken(&f.value)) || base.as_ref().is_some_and(|x| loose(x)),
            ExprKind::Macro(_, list) => list.iter().any(loose),
            ExprKind::Format(pieces) => pieces.iter().any(|p| p.arg.iter().chain(&p.spec_args).any(loose)),
            _ => false,
        }
    }

    // Is there a row of things in `e` of which the first may wait for the others when one of those leaves, as in `f(a, b?)`?
    fn has_waiting(&self, e: &Expr) -> bool {
        let mut row: Vec<&Expr> = Vec::new();
        match &e.kind {
            ExprKind::Call(_, args) | ExprKind::Tuple(args) | ExprKind::Array(args, _) | ExprKind::Macro(_, args) => row.extend(args),
            ExprKind::Method(x, _, _, args) => {
                row.push(x);
                row.extend(args);
            }
            ExprKind::Struct(_, fields, base) => {
                row.extend(fields.iter().map(|f| &f.value));
                row.extend(base.iter().map(|x| &**x));
            }
            ExprKind::Assign(_, p, x) => row.extend([&**x, &**p]),
            ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => row.extend([&**a, &**b]),
            ExprKind::Unary(_, x) | ExprKind::Cast(x, _) | ExprKind::Ref(_, x) | ExprKind::Field(x, _) | ExprKind::Try(x) | ExprKind::Let(_, x) | ExprKind::Await(x) | ExprKind::Match(x, _) | ExprKind::Repeat(x, _, _) => row.push(x),
            ExprKind::If(x, _, _) => row.push(x),
            ExprKind::Break(_, Some(x)) | ExprKind::Return(Some(x)) => row.push(x),
            _ => {}
        }
        row.iter().any(|x| self.has_waiting(x)) || row.iter().take(row.len().max(1) - 1).any(|x| self.is_droppable(x))
    }

    // Everything from `depth` on is left behind by a `return` or the like.
    pub fn drops_on_the_way(&mut self, depth: usize) {
        if self.flow.as_ref().and_then(|f| f.known.as_ref()).is_some_and(|k| k.waits) {
            self.throws();
        }
        self.drops_from(depth);
    }

    // The variables from `depth` on are dropped, the last one first.
    pub fn drops_from(&mut self, depth: usize) {
        if !self.knows() {
            return;
        }
        for k in (depth..self.depth()).rev() {
            let Some(f) = &self.flow else { return };
            let id = f.live[k];
            if f.now.as_ref().is_some_and(|now| now.contains(&(id, sign("+", &[])))) && self.cx.has_drop_glue(&self.cx.exact(&self.cx.types[id]), 0) {
                self.throws_past(k);
            }
        }
    }
}
