// What only shows while a program is being compiled, and changes the Ruby of what is written already: that somebody wants the
// address of an i32, prints an iterator, clones a closure that changes. Each has a name here; for types, their own.
//
// Nobody can ask without being written down. Whoever was told that something is not known may turn out to have been told
// wrong, and is then written again: see `Gen::mend`.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

// Neither one function nor another.
pub const ELSEWHERE: usize = usize::MAX;

#[derive(Default)]
pub struct Findings {
    known: HashSet<String>,
    wanted: HashSet<String>,
    asked: RefCell<HashMap<String, HashSet<usize>>>, // who was told that these are not known
    at: usize, // the function being written, or ELSEWHERE
}

impl Findings {
    pub fn new(known: HashSet<String>) -> Findings {
        Findings { known, at: ELSEWHERE, ..Findings::default() }
    }

    // For questions of the function being written, about its own text.
    pub fn is_known(&self, key: &str) -> bool {
        self.ask(key, self.at)
    }

    // The same if the answer goes into something that is kept, or that others see. See also `Gen::for_all`.
    pub fn is_known_for_all(&self, key: &str) -> bool {
        self.ask(key, ELSEWHERE)
    }

    fn ask(&self, key: &str, by: usize) -> bool {
        let known = self.known.contains(key);
        if !known {
            self.asked.borrow_mut().entry(key.to_string()).or_insert_with(HashSet::new).insert(by);
        }
        known
    }

    // Another function is written from here on. => the one that was until now.
    pub fn move_to(&mut self, at: usize) -> usize {
        std::mem::replace(&mut self.at, at)
    }

    // Finds one out. If nobody has asked yet, it is as if it had been known from the start.
    pub fn want(&mut self, key: String) {
        if !self.asked.borrow().contains_key(&key) {
            self.known.insert(key.clone());
        }
        self.wanted.insert(key);
    }

    fn missing(&self) -> Vec<String> {
        self.wanted.difference(&self.known).cloned().collect()
    }

    // Takes in what was missing. => who asked for it too early, ELSEWHERE last.
    pub fn learn(&mut self) -> Vec<usize> {
        let missing = self.missing();
        let asked = self.asked.borrow();
        let mut who: Vec<usize> = missing.iter().filter_map(|k| asked.get(k)).flatten().copied().collect();
        who.sort();
        who.dedup();
        self.known.extend(missing);
        who
    }

    // Is everything known that is wanted?
    pub fn is_complete(&self) -> bool {
        self.missing().is_empty()
    }

    pub fn into_wanted(self) -> HashSet<String> {
        self.wanted
    }
}
