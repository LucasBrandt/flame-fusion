// Arrays that patterns take apart. rustc drops an array in pieces, the last one first, wherever some of it may be gone
// (compiler/rustc_mir_transform/src/elaborate_drop.rs), whichever way led there: all that leave a function, or go on with a loop, share one
// drop (`DropTree` in rustc_mir_build). The pieces are those of all patterns in the function. So this goes through a body the way that
// control does, and notes what may be gone by then. `Finder` in src/captures.rs knows what moves what, and calls what is in here.
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::captures::*;
use crate::infer::*;
use crate::leaks::*;
use crate::questions::*;

pub type Part = (usize, Vec<String>); // of the variable whose pattern has this id
pub type Gone = Option<Rc<HashSet<Part>>>; // what may be gone, or None where nobody gets to

#[derive(Default)]
pub struct Flow {
    pub now: Gone,
    exact: bool, // does it matter what patterns ask?
    asked: Vec<Vec<Pair>>, // what a pattern asks, while that is all it is about: see src/questions.rs
    pub live: Vec<usize>,
    ways: Vec<Way>,
    pub ends: HashMap<usize, HashSet<Part>>, // when a variable's block came to its end
    taken: HashMap<usize, HashSet<Part>>, // for something without a name: when the pattern did fit, while `ends` is for when it did not
    pub exits: Vec<Exit>,
    pub assigned: Vec<(usize, Part, Rc<HashSet<Part>>)>, // before a place got something else
    named: HashSet<usize>, // those that are a variable, and not what one leads to
    pub lent: HashSet<usize>, // the variables that a `&` or a `&raw` is written for
    pub pointed: HashSet<usize>, // those of them with a `&raw`, which may be used for longer than what is in there
    left: Vec<(usize, usize)>, // where those are moved away as a whole, and which
    pub moves: Vec<(usize, Part)>, // where a part is, as far as something is `known`
    pub reached: HashSet<usize>, // the variables with a `&mut`, written or not
    pub parts: Vec<(usize, Vec<Step>, Ty)>, // what is moved out of variables anywhere, as far as rustc keeps an account of it
    pub known: Option<Known>, // see src/leaks.rs
}

// How the places that are assigned to are found. An address stays the same, whatever comes there.
#[derive(Default)]
pub struct Renewed {
    pub whole: HashSet<usize>, // with what they had
    pub known: HashSet<usize>, // those of them that somebody has the address of
    pub empty: HashSet<usize>, // without it, or perhaps: only of variables that somebody has the address of
    pub leaving: HashSet<(usize, usize)>, // where that was moved away, and which variable it was
    pub behind: HashSet<(usize, usize)>, // the same for those that get nothing new, except through a pointer
}

// Where `break` and `continue` go.
struct Way {
    label: String,
    is_loop: bool,
    id: usize,
    depth: usize, // how many variables are from outside
    left: Gone,
    again: Gone,
}

pub struct Exit {
    pub id: usize,
    pub to: (usize, bool),
    pub over: Vec<usize>, // the variables that end there
    pub gone: Rc<HashSet<Part>>,
}

// An array that patterns take apart.
pub struct Cut {
    pub root: usize,
    pub steps: Vec<Step>, // where in the variable it is
    pub at: Vec<usize>,
    pub ty: Ty,
    pub ends: bool, // is it in pieces when its block comes to its end?
    pub taken: bool, // the same for something without a name that a pattern did fit
    pub others: Vec<usize>, // the ways out of there for which that is different
    pub assigned: Vec<usize>, // where a new one comes, and the old one is in pieces
    pub flag: String, // the variable that says that one of the `others` was taken
}

pub enum Out<'a> {
    Return,
    Break(&'a str),
    Continue(&'a str),
}

pub fn names(steps: &[Step]) -> Vec<String> {
    steps.iter().map(|s| s.field.clone()).collect()
}

pub fn either(a: Gone, b: Gone) -> Gone {
    match (a, b) {
        (Some(a), Some(b)) if Rc::ptr_eq(&a, &b) => Some(a),
        (Some(mut a), Some(b)) => {
            Rc::make_mut(&mut a).extend(b.iter().cloned());
            Some(a)
        }
        (a, b) => a.or(b),
    }
}

// Without the parts of these variables. Mostly there are none, and then this stays the one that others have, too.
fn lose(now: &mut Rc<HashSet<Part>>, of: &dyn Fn(&usize) -> bool) {
    if now.iter().any(|(r, _)| of(r)) {
        Rc::make_mut(now).retain(|(r, _)| !of(r));
    }
}

impl Flow {
    pub fn has(&self, id: usize) -> bool {
        self.live.contains(&id)
    }

    pub fn splits_at(&self, id: usize) -> bool {
        self.taken.contains_key(&id)
    }

    // The assignments to something that is still there, but for some fields. (An array remembers which of its items are gone.)
    fn whole(&self) -> HashSet<usize> {
        let gone = |(_, (root, path), gone): &&(usize, Part, Rc<HashSet<Part>>)| gone.iter().any(|(r, p)| r == root && (path.starts_with(p) || p.starts_with(path) && p.iter().any(|s| s.starts_with('['))));
        let some: HashSet<usize> = self.assigned.iter().filter(gone).map(|a| a.0).collect();
        self.assigned.iter().map(|a| a.0).filter(|id| !some.contains(id)).collect()
    }

    fn renewed(&self) -> Renewed {
        let whole = self.whole();
        let roots: HashSet<usize> = self.assigned.iter().filter(|(id, (root, _), _)| *root != 0 && self.named.contains(id) && self.lent.contains(root) && !whole.contains(id)).map(|a| a.1.0).collect();
        let empty = self.assigned.iter().filter(|(id, (root, _), _)| self.named.contains(id) && roots.contains(root) && !whole.contains(id)).map(|a| a.0).collect();
        let leaving = self.left.iter().filter(|(_, root)| roots.contains(root)).copied().collect();
        let known = self.assigned.iter().filter(|(id, (root, _), _)| self.named.contains(id) && self.lent.contains(root) && whole.contains(id)).map(|a| a.0).collect();
        let behind = self.left.iter().filter(|(_, root)| self.pointed.contains(root) && !roots.contains(root)).copied().collect();
        Renewed { whole, known, empty, leaving, behind }
    }

    fn finish(self) -> Vec<Cut> {
        // (What only was asked for matters if it is moved somewhere.)
        let known = |r: usize, p: &[String]| self.parts.iter().any(|(root, steps, _)| *root == r && names(steps).starts_with(p));
        let is_gone = |gone: &HashSet<Part>, root: usize, path: &[String]| {
            gone.iter().any(|(r, p)| *r == root && (p.starts_with(path) || path.starts_with(p)) && known(*r, p))
        };
        let mut out: Vec<Cut> = Vec::new();
        for (root, steps, _) in &self.parts {
            for (k, s) in steps.iter().enumerate() {
                let Some(at) = s.field.strip_prefix('[').and_then(|i| i.trim_end_matches(']').parse::<usize>().ok()) else { continue };
                let same = |c: &Cut| c.root == *root && names(&c.steps) == names(&steps[..k]);
                if let Some(c) = out.iter_mut().find(|c| same(c)) {
                    if !c.at.contains(&at) {
                        c.at.push(at);
                    }
                    continue;
                }
                out.push(Cut { root: *root, steps: steps[..k].to_vec(), at: vec![at], ty: s.of.clone(), ends: false, taken: false, others: Vec::new(), assigned: Vec::new(), flag: String::new() });
            }
        }
        for c in &mut out {
            c.at.sort();
            let path = names(&c.steps);
            let ways: Vec<&Exit> = self.exits.iter().filter(|x| x.over.contains(&c.root)).collect();
            let open = |to: (usize, bool)| ways.iter().any(|x| x.to == to && is_gone(&x.gone, c.root, &path));
            c.ends = match self.ends.get(&c.root) {
                Some(gone) => is_gone(gone, c.root, &path),
                None => ways.first().is_some_and(|x| open(x.to)),
            };
            c.taken = self.taken.get(&c.root).map_or(c.ends, |gone| is_gone(gone, c.root, &path));
            c.others = ways.iter().filter(|x| open(x.to) != c.taken).map(|x| x.id).collect();
            c.assigned = self.assigned.iter().filter(|(_, (root, to), gone)| *root == c.root && path.starts_with(to) && is_gone(gone, *root, &path)).map(|(id, _, _)| *id).collect();
        }
        out
    }
}

impl Cx {
    // (`leaks`: does the program write through raw pointers?)
    pub fn cuts_in_fn(&self, f: &FnDef, leaks: bool) -> (Vec<Cut>, Renewed, Vec<Leak>) {
        let mut own = HashSet::from([0]);
        f.params.iter().for_each(|p| collect(&p.pat, &mut own));
        let Some(b) = &f.body else { return Default::default() };
        self.follow(own, leaks, &mut |f| f.block(b))
    }

    // Those of a closure or an `async` block, with what it has taken along.
    pub fn cuts_in_closure(&self, e: &Expr, leaks: bool) -> (Vec<Cut>, Renewed, Vec<Leak>) {
        let mut own: HashSet<usize> = self.captured(e).into_iter().filter(|c| c.by == Use::Value).map(|c| c.root).collect();
        match &e.kind {
            ExprKind::Closure(params, body, _) => {
                params.iter().for_each(|p| collect(&p.pat, &mut own));
                // (An async closure only lends its future what it has: all of that is still there.)
                let lends = matches!(&body.kind, ExprKind::Async(_, Takes::Params));
                self.follow(own, leaks && !lends, &mut |f| f.used(body, None))
            }
            ExprKind::Async(b, _) => self.follow(own, leaks, &mut |f| f.block(b)),
            _ => Default::default(),
        }
    }

    fn follow(&self, own: HashSet<usize>, leaks: bool, body: &mut dyn FnMut(&mut Finder)) -> (Vec<Cut>, Renewed, Vec<Leak>) {
        let mut own: Vec<usize> = own.into_iter().collect();
        own.sort();
        let mut walk = |exact: bool, known: Option<Known>| {
            let mut f = Finder::new(self);
            f.flow = Some(Flow { now: Some(Rc::new(HashSet::new())), live: own.clone(), exact, known, ..Flow::default() });
            own.iter().for_each(|root| f.there(*root, &[]));
            body(&mut f);
            f.leave(0);
            f.flow.take().unwrap_or_default()
        };
        // First only what is moved anywhere: that is quick, and in most functions it is all. (Arms that nobody gets to do not count.)
        let mut flow = walk(false, None);
        let mut doubtful = if leaks { flow.doubtful(self) } else { Vec::new() };
        if !doubtful.is_empty() || flow.parts.iter().any(|(_, steps, _)| steps.iter().any(|s| s.field.starts_with('['))) {
            flow = walk(true, None);
            doubtful = if leaks { flow.doubtful(self) } else { Vec::new() };
        }
        let leaks = if doubtful.is_empty() { Vec::new() } else { walk(true, Some(Known::of(doubtful))).leaks() };
        let renewed = flow.renewed();
        (flow.finish(), renewed, leaks)
    }
}

// All of this does nothing if there is no `flow`.
impl Finder<'_> {
    pub fn now(&self) -> Gone {
        self.flow.as_ref().and_then(|f| f.now.clone())
    }

    // Goes on from there. => how it was here
    pub fn go_on(&mut self, from: Gone) -> Gone {
        self.flow.as_mut().and_then(|f| std::mem::replace(&mut f.now, from))
    }

    pub fn join(&mut self, other: Gone) {
        if let Some(f) = &mut self.flow {
            f.now = either(f.now.take(), other);
        }
    }

    pub fn moved(&mut self, p: &Held) {
        let Some(f) = &mut self.flow else { return };
        if p.cut || f.now.is_none() {
            return;
        }
        let steps: Vec<Step> = p.steps.iter().filter(|s| s.field != "*").cloned().collect();
        if p.steps.is_empty() {
            f.left.push((p.at, p.root));
        }
        if let Some(now) = &mut f.now {
            Rc::make_mut(now).insert((p.root, names(&steps)));
        }
        let path = names(&steps);
        if f.known.is_some() {
            f.moves.push((p.at, (p.root, path.clone())));
        }
        self.takes_part(p, false);
        self.not_there(p.root, &path);
    }

    // `&x`, or of a part of it
    pub fn lends(&mut self, x: &Expr, raw: bool) {
        let Some(f) = &mut self.flow else { return };
        let mut x = x;
        while let ExprKind::Field(of, _) | ExprKind::Index(of, _) = &x.kind {
            x = of;
        }
        if let (ExprKind::Path(_), Some(root)) = (&x.kind, self.cx.meant.get(&x.id)) {
            f.lent.insert(*root);
            if raw {
                f.pointed.insert(*root);
            }
        }
    }

    pub fn depth(&self) -> usize {
        self.flow.as_ref().map_or(0, |f| f.live.len())
    }

    // Something without a name, which is there until this is left.
    pub fn stays(&mut self, id: usize) {
        let Some(f) = &mut self.flow else { return };
        f.now.iter_mut().for_each(|now| lose(now, &|r| *r == id));
        f.live.push(id);
    }

    // It ends here if the pattern does not fit, and with what is around it if that does.
    pub fn splits(&mut self, id: usize, no: &Gone) {
        let Some(f) = &mut self.flow else { return };
        f.taken.entry(id).or_default();
        let ends = f.ends.entry(id).or_default();
        no.iter().for_each(|no| ends.extend(no.iter().filter(|(r, _)| *r == id).cloned()));
    }

    // The variables of a pattern, which have something in them or not.
    pub fn declare(&mut self, p: &Pat, full: bool) {
        let Some(f) = &mut self.flow else { return };
        let mut ids = HashSet::new();
        collect(p, &mut ids);
        let mut ids: Vec<usize> = ids.into_iter().collect();
        ids.sort();
        if let Some(now) = &mut f.now {
            lose(now, &|r| ids.contains(r));
            if !full {
                Rc::make_mut(now).extend(ids.iter().map(|id| (*id, Vec::new())));
            }
        }
        f.live.extend(ids);
        if full {
            self.filled(p);
        }
    }

    // It is not this variant.
    pub fn empty(&mut self, p: &Held, variant: &str) {
        let mut path = names(&p.owned());
        path.push(format!("@{}", variant));
        self.not_there(p.root, &path);
        if let Some(Some(now)) = self.flow.as_mut().map(|f| &mut f.now) {
            Rc::make_mut(now).insert((p.root, path));
        }
    }

    // Is this only about what patterns ask?
    pub fn trying(&self) -> bool {
        self.flow.as_ref().is_some_and(|f| !f.asked.is_empty())
    }

    // Everything that is asked while `run` goes through a pattern.
    pub fn asked(&mut self, run: &mut dyn FnMut(&mut Self)) -> Vec<Pair> {
        let Some(f) = &mut self.flow else { return Vec::new() };
        f.asked.push(Vec::new());
        run(self);
        self.flow.as_mut().and_then(|f| f.asked.pop()).unwrap_or_default()
    }

    pub fn asks(&mut self, pair: Pair) {
        if let Some(list) = self.flow.as_mut().and_then(|f| f.asked.last_mut()) {
            list.push(pair);
        }
    }

    // How things are in each of several arms, and where no pattern fits.
    pub fn tries(&mut self, p: &Held, arms: &[(&Pat, bool)]) -> (Vec<Gone>, Gone) {
        if !self.flow.as_ref().is_some_and(|f| f.exact) {
            return (arms.iter().map(|_| self.now()).collect(), self.now());
        }
        let mut place = p.clone();
        if p.cut {
            place.steps.clear();
            place.cut = false;
        }
        let asked = arms.iter().map(|(pat, guard)| (self.asked(&mut |f| f.pattern(&place, pat, None)), *guard, has_names(pat))).collect();
        self.sorted(p, asked)
    }

    // The end of a block.
    pub fn leave(&mut self, depth: usize) {
        self.drops_from(depth);
        let Some(f) = &mut self.flow else { return };
        let over = f.live.split_off(depth);
        let Some(now) = &mut f.now else { return };
        for root in &over {
            let at = if f.taken.contains_key(root) { &mut f.taken } else { &mut f.ends };
            at.entry(*root).or_default().extend(now.iter().filter(|(r, _)| r == root).cloned());
        }
        lose(now, &|r| over.contains(r));
    }

    pub fn exit(&mut self, id: usize, to: Out) {
        if self.knows() {
            let depth = match &to {
                Out::Return => Some(0),
                Out::Break(l) | Out::Continue(l) => self.flow.as_ref().and_then(|f| f.ways.iter().rev().find(|w| if l.is_empty() { w.is_loop } else { w.label == **l })).map(|w| w.depth),
            };
            depth.iter().for_each(|d| self.drops_on_the_way(*d));
        }
        let Some(f) = &mut self.flow else { return };
        let Some(gone) = f.now.clone() else { return };
        let (label, again) = match to {
            Out::Return => return f.exits.push(Exit { id, to: (usize::MAX, false), over: f.live.clone(), gone }),
            Out::Break(l) => (l, false),
            Out::Continue(l) => (l, true),
        };
        let Some(way) = f.ways.iter_mut().rev().find(|w| if label.is_empty() { w.is_loop } else { w.label == label }) else { return };
        let at = if again { &mut way.again } else { &mut way.left };
        let over = f.live[way.depth..].to_vec();
        let mut there = Rc::clone(&gone);
        lose(&mut there, &|r| over.contains(r));
        *at = either(at.take(), Some(there));
        f.exits.push(Exit { id, to: (way.id, again), over, gone });
    }

    fn enter(&mut self, id: usize, label: &str, is_loop: bool) {
        if let Some(f) = &mut self.flow {
            f.ways.push(Way { label: label.to_string(), is_loop, id, depth: f.live.len(), left: None, again: None });
        }
    }

    pub fn labeled(&mut self, id: usize, label: &str, b: &Block) {
        self.enter(id, label, false);
        self.block(b);
        let way = self.flow.as_mut().and_then(|f| f.ways.pop());
        self.join(way.and_then(|w| w.left));
    }

    // `once` around a loop gives how things are where that ends by itself.
    pub fn looped(&mut self, id: usize, label: &str, once: &mut dyn FnMut(&mut Self) -> Gone) {
        self.enter(id, label, true);
        let mut head = self.now();
        loop {
            let over = once(self);
            let back = self.now();
            let Some(f) = &mut self.flow else { return };
            let again = f.ways.last().and_then(|w| w.again.clone());
            let next = either(head.clone(), either(back, again));
            if next == head {
                f.now = either(over, f.ways.pop().and_then(|w| w.left));
                return;
            }
            f.now = next.clone();
            head = next;
        }
    }

    // `p = ..`
    pub fn renewed(&mut self, id: usize, p: &Held) {
        let Some(f) = &mut self.flow else { return };
        let Some(now) = &mut f.now else { return };
        if p.cut || p.behind() || f.known.is_none() && p.steps.iter().any(|s| s.field == "*") {
            return;
        }
        let path = names(&p.owned());
        f.assigned.push((id, (p.root, path.clone()), now.clone()));
        if p.steps.is_empty() {
            f.named.insert(id);
        }
        Rc::make_mut(now).retain(|(r, to)| *r != p.root || !to.starts_with(&path) || is_sign(to));
        self.there(p.root, &path);
    }
}
