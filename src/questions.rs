// What a list of patterns asks about a value, and in which order: what is known in an arm depends on it, and so does what is dropped after
// it (see src/cuts.rs). This follows rustc step by step (compiler/rustc_mir_build/src/builder/matches: `match_candidates`, buckets.rs): it asks
// what the first pattern left wants to know first, sorts those that come next by the answer for as long as they want to know it, too, and
// goes on with each of the heaps. Whoever is left in any of them comes to the patterns after those, and is asked everything again.
use crate::captures::*;
use crate::cuts::*;

#[derive(Clone, PartialEq)]
pub enum Case {
    Variant(String),
    Bool(bool),
    Number(String, Option<i128>), // (None if it is a constant)
    Equal(String), // anything else that is compared
    Range(String, Option<(i128, i128)>),
    Length(usize, bool), // of a slice: or more?
}

#[derive(Clone)]
pub enum Pair {
    Ask(Held, Case, Vec<Pair>), // and what is asked if that is so
    Or(Vec<(Vec<Pair>, bool)>), // the bool: does it have variables?
}

#[derive(Clone, PartialEq)]
enum Answer {
    Variant(String),
    Number(String),
    Yes,
    No,
}

// On the way from one block to the next: which variant that is, or which ones it is not.
struct Way {
    to: usize,
    known: Option<(Held, Result<String, Vec<String>>)>,
}

struct Candidate {
    pairs: Vec<Pair>,
    guard: bool,
    binds: bool,
    subs: Vec<usize>, // the sides of a `|`
    fits: usize, // the block where it does
    fails: usize, // and the one where it did, but its guard does not hold
}

#[derive(Default)]
struct Tree {
    list: Vec<Candidate>,
    blocks: Vec<Vec<Way>>,
}

fn is_or(p: &Pair) -> bool {
    matches!(p, Pair::Or(_))
}

fn contains(range: &Option<(i128, i128)>, n: &Option<i128>) -> Option<bool> {
    let ((from, to), n) = ((*range)?, (*n)?);
    Some(from <= n && n <= to)
}

impl Tree {
    fn block(&mut self) -> usize {
        self.blocks.push(Vec::new());
        self.blocks.len() - 1
    }

    fn goes(&mut self, from: usize, to: usize) {
        self.blocks[from].push(Way { to, known: None });
    }

    fn candidate(&mut self, pairs: Vec<Pair>, guard: bool, binds: bool) -> usize {
        self.list.push(Candidate { pairs, guard, binds, subs: Vec::new(), fits: 0, fails: 0 });
        let id = self.list.len() - 1;
        self.sort(id);
        id
    }

    // A `|` waits for the others.
    fn sort(&mut self, id: usize) {
        self.list[id].pairs.sort_by_key(is_or);
    }

    fn starts_with_or(&self, id: usize) -> bool {
        self.list[id].pairs.first().is_some_and(is_or)
    }

    fn leaves(&self, id: usize) -> Vec<usize> {
        let subs = &self.list[id].subs;
        if subs.is_empty() { vec![id] } else { subs.iter().flat_map(|s| self.leaves(*s)).collect() }
    }

    // => where those get that none of the list fits
    fn matches(&mut self, start: usize, list: Vec<usize>) -> usize {
        let mut start = start;
        let mut list = list;
        while let Some(first) = list.first().copied() {
            if self.list[first].pairs.is_empty() {
                self.list[first].fits = start;
                start = self.block();
                self.list[first].fails = start;
                list.remove(0);
            } else if list.iter().any(|c| self.starts_with_or(*c)) {
                let last = list.iter().position(|c| self.starts_with_or(*c) && self.list[*c].pairs.len() > 1);
                let rest = list.split_off(last.map_or(list.len(), |at| at + 1));
                start = self.expand(start, &list);
                list = rest;
            } else {
                let (next, done) = self.ask(start, &list);
                start = next;
                list = list.split_off(done);
            }
        }
        start
    }

    fn expand(&mut self, start: usize, list: &[usize]) -> usize {
        let mut all = Vec::new();
        for c in list {
            if !self.starts_with_or(*c) {
                all.push(*c);
                continue;
            }
            let guard = self.list[*c].guard;
            if let Pair::Or(sides) = self.list[*c].pairs.remove(0) {
                let subs: Vec<usize> = sides.into_iter().map(|(pairs, binds)| self.candidate(pairs, guard, binds)).collect();
                all.extend(subs.iter().copied());
                self.list[*c].subs = subs;
            }
        }
        let rest = self.matches(start, all);
        for c in list {
            self.merge(*c);
        }
        if let Some(last) = list.last() {
            self.after_or(*last);
        }
        rest
    }

    // Sides without variables lead to the same place.
    fn merge(&mut self, id: usize) {
        let subs = self.list[id].subs.clone();
        if subs.is_empty() || self.list[id].guard || subs.iter().any(|s| self.list[*s].binds || !self.list[*s].subs.is_empty()) {
            return;
        }
        let shared = self.block();
        for s in subs {
            self.goes(self.list[s].fits, shared);
            self.list[id].fails = self.list[s].fails;
        }
        self.list[id].fits = shared;
        self.list[id].subs = Vec::new();
    }

    // What else there was in a pattern with a `|`, for each of the sides.
    fn after_or(&mut self, id: usize) {
        let rest = std::mem::take(&mut self.list[id].pairs);
        if rest.is_empty() {
            return;
        }
        let leaves = self.leaves(id);
        let last = leaves.last().map_or(0, |l| self.list[*l].fails);
        for l in leaves {
            self.list[l].pairs = rest.clone();
            let fails = self.list[l].fails;
            let start = self.list[l].fits;
            let end = self.matches(start, vec![l]);
            self.goes(end, if self.list[l].guard { fails } else { last });
        }
    }

    // => where all go that it did not help, and how many of the list are through with it
    fn ask(&mut self, start: usize, list: &[usize]) -> (usize, usize) {
        let rest = self.block();
        let Pair::Ask(place, case, _) = self.list[list[0]].pairs[0].clone() else { return (rest, 1) };
        let mut heaps: Vec<(Answer, Vec<usize>)> = Vec::new();
        let mut done = 0;
        for c in list {
            let Some(answer) = self.answer(*c, &place, &case, &heaps) else { break };
            done += 1;
            match heaps.iter().position(|(a, _)| *a == answer) {
                Some(at) => heaps[at].1.push(*c),
                None => heaps.push((answer, vec![*c])),
            }
        }
        let mut variants = Vec::new();
        let mut answers = Vec::new();
        for (answer, heap) in heaps {
            let first = self.block();
            let end = self.matches(first, heap);
            self.goes(end, rest);
            let known = match &answer {
                Answer::Variant(name) => {
                    variants.push(name.clone());
                    Some((place.clone(), Ok(name.clone())))
                }
                _ => None,
            };
            self.blocks[start].push(Way { to: first, known });
            answers.push(answer);
        }
        let all = answers.contains(&Answer::No) && (answers.contains(&Answer::Yes) || matches!(case, Case::Number(_, _)));
        if !all {
            // (Even if there is no other variant.)
            let known = if variants.is_empty() { None } else { Some((place, Err(variants))) };
            self.blocks[start].push(Way { to: rest, known });
        }
        (rest, done)
    }

    // Which answer to `case` does this one want, if it wants a certain one? What is settled by that is not asked again.
    fn answer(&mut self, id: usize, place: &Held, case: &Case, heaps: &[(Answer, Vec<usize>)]) -> Option<Answer> {
        let path = names(&place.steps);
        let at = self.list[id].pairs.iter().position(|p| matches!(p, Pair::Ask(x, _, _) if names(&x.steps) == path))?;
        let Pair::Ask(_, wanted, _) = &self.list[id].pairs[at] else { return None };
        let (answer, settled) = match (case, wanted) {
            (Case::Variant(_), Case::Variant(v)) => (Answer::Variant(v.clone()), true),
            (Case::Bool(_), Case::Bool(b)) => (if *b { Answer::Yes } else { Answer::No }, true),
            (Case::Number(_, _), Case::Number(text, n)) => {
                let covers = |p: &Pair| matches!(p, Pair::Ask(x, Case::Range(_, range), _) if names(&x.steps) == path && contains(range, n) != Some(false));
                if heaps.iter().any(|(a, heap)| *a == Answer::No && heap.iter().any(|c| self.list[*c].pairs.iter().any(covers))) {
                    return None;
                }
                (Answer::Number(text.clone()), true)
            }
            (Case::Number(_, _), Case::Range(_, range)) => {
                let is_out = |a: &Answer| match a {
                    Answer::Number(text) => contains(range, &text.parse().ok()) == Some(false),
                    _ => true,
                };
                if !heaps.iter().all(|(a, _)| is_out(a)) {
                    return None;
                }
                (Answer::No, false)
            }
            (Case::Length(n, false), Case::Length(m, more)) => match (n == m, *more) {
                (true, false) => (Answer::Yes, true),
                _ if n < m || !more => (Answer::No, false),
                _ => return None,
            },
            (Case::Length(n, true), Case::Length(m, more)) => match (n == m, *more) {
                (true, true) => (Answer::Yes, true),
                _ if n <= m => (Answer::Yes, false),
                (_, false) => (Answer::No, false),
                _ => return None,
            },
            (Case::Range(a, _), Case::Range(b, _)) if a == b => (Answer::Yes, true),
            (Case::Range(_, a), Case::Range(_, b)) => {
                let ((from, to), (first, last)) = ((*a)?, (*b)?);
                if from <= last && first <= to {
                    return None;
                }
                (Answer::No, false)
            }
            (Case::Range(_, range), Case::Number(_, n)) => {
                if contains(range, n)? {
                    return None;
                }
                (Answer::No, false)
            }
            (Case::Equal(a), Case::Equal(b)) => if a == b { (Answer::Yes, true) } else { (Answer::No, false) },
            _ => return None,
        };
        if settled {
            if let Pair::Ask(_, _, pairs) = self.list[id].pairs.remove(at) {
                self.list[id].pairs.extend(pairs);
                self.sort(id);
            }
        }
        Some(answer)
    }

    // The blocks that can be reached, each after all that lead to it.
    fn order(&self, at: usize, seen: &mut Vec<bool>, out: &mut Vec<usize>) {
        if std::mem::replace(&mut seen[at], true) {
            return;
        }
        for w in &self.blocks[at] {
            self.order(w.to, seen, out);
        }
        out.push(at);
    }
}

impl Finder<'_> {
    // How things are in each arm (`true`: it has a guard), and if none fits. That guards do something themselves is not in it.
    pub fn sorted(&mut self, from: &Held, arms: Vec<(Vec<Pair>, bool, bool)>) -> (Vec<Gone>, Gone) {
        let mut tree = Tree::default();
        let start = tree.block();
        let list: Vec<usize> = arms.into_iter().map(|(pairs, guard, binds)| tree.candidate(pairs, guard, binds)).collect();
        let end = tree.matches(start, list.clone());
        let leaves: Vec<Vec<usize>> = list.iter().map(|c| tree.leaves(*c)).collect();
        for l in leaves.iter().flatten() {
            let x = &tree.list[*l];
            if x.guard {
                let (fits, fails) = (x.fits, x.fails);
                tree.goes(fits, fails);
            }
        }
        let mut order = Vec::new();
        tree.order(start, &mut vec![false; tree.blocks.len()], &mut order);
        let mut states: Vec<Gone> = tree.blocks.iter().map(|_| None).collect();
        let before = self.now();
        states[start] = before.clone();
        for at in order.iter().rev() {
            for w in &tree.blocks[*at] {
                self.go_on(states[*at].clone());
                if let Some((place, known)) = w.known.as_ref().filter(|(place, _)| !from.cut && !place.behind()) {
                    match known {
                        Ok(name) => self.variants(&place.ty).iter().filter(|v| *v != name).for_each(|v| self.empty(place, v)),
                        Err(names) => names.iter().for_each(|v| self.empty(place, v)),
                    }
                }
                let state = self.go_on(None);
                states[w.to] = either(states[w.to].take(), state);
            }
        }
        self.go_on(before);
        let fits = leaves.iter().map(|all| all.iter().fold(None, |sum, l| either(sum, states[tree.list[*l].fits].clone()))).collect();
        (fits, states[end].take())
    }
}
