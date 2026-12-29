//! A B-tree map with small fixed-capacity nodes, range scans, and structural checks.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fmt::{self, Debug};
use std::ops::{Bound, ControlFlow, Index, RangeBounds};

const MIN: usize = 2; // minimum keys per node, except the root
const MAX: usize = 2 * MIN + 1;

struct Node<K, V> {
    entries: Vec<(K, V)>,
    children: Vec<Box<Node<K, V>>>,
}

pub struct BTree<K, V> {
    root: Option<Box<Node<K, V>>>,
    len: usize,
}

impl<K, V> Default for BTree<K, V> {
    fn default() -> Self {
        BTree { root: None, len: 0 }
    }
}

enum Insert<K, V> {
    Replaced(V),
    Fit,
    Split((K, V), Box<Node<K, V>>),
}

impl<K: Ord, V> Node<K, V> {
    fn leaf(entry: (K, V)) -> Box<Self> {
        Box::new(Node { entries: vec![entry], children: vec![] })
    }
    fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
    fn search<Q: Ord + ?Sized>(&self, key: &Q) -> Result<usize, usize>
    where
        K: Borrow<Q>,
    {
        self.entries.binary_search_by(|(k, _)| k.borrow().cmp(key))
    }

    fn insert(&mut self, key: K, value: V) -> Insert<K, V> {
        let i = match self.search(&key) {
            Ok(i) => return Insert::Replaced(std::mem::replace(&mut self.entries[i].1, value)),
            Err(i) => i,
        };
        if self.is_leaf() {
            self.entries.insert(i, (key, value));
        } else {
            match self.children[i].insert(key, value) {
                Insert::Split(mid, right) => {
                    self.entries.insert(i, mid);
                    self.children.insert(i + 1, right);
                }
                done => return done,
            }
        }
        if self.entries.len() <= MAX {
            return Insert::Fit;
        }
        let half = self.entries.len() / 2;
        let right = Box::new(Node {
            entries: self.entries.split_off(half + 1),
            children: if self.is_leaf() { vec![] } else { self.children.split_off(half + 1) },
        });
        Insert::Split(self.entries.pop().unwrap(), right)
    }

    fn remove<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
    {
        let removed;
        let touched;
        match self.search(key) {
            Ok(i) if self.is_leaf() => return Some(self.entries.remove(i)),
            Ok(i) => {
                let pred = self.children[i].pop_last();
                removed = std::mem::replace(&mut self.entries[i], pred);
                touched = i;
            }
            Err(_) if self.is_leaf() => return None,
            Err(i) => {
                removed = self.children[i].remove(key)?;
                touched = i;
            }
        }
        self.rebalance(touched);
        Some(removed)
    }

    fn pop_last(&mut self) -> (K, V) {
        if self.is_leaf() {
            return self.entries.pop().expect("nodes are never empty");
        }
        let last = self.children.len() - 1;
        let e = self.children[last].pop_last();
        self.rebalance(last);
        e
    }

    fn rebalance(&mut self, i: usize) {
        if self.children[i].entries.len() >= MIN {
            return;
        }
        if i > 0 && self.children[i - 1].entries.len() > MIN {
            let [left, cur] = &mut self.children[i - 1..=i] else { unreachable!() };
            let up = left.entries.pop().unwrap();
            let down = std::mem::replace(&mut self.entries[i - 1], up);
            cur.entries.insert(0, down);
            if let Some(c) = left.children.pop() {
                cur.children.insert(0, c);
            }
        } else if self.children.get(i + 1).is_some_and(|r| r.entries.len() > MIN) {
            let (a, b) = self.children.split_at_mut(i + 1);
            let (cur, right) = (&mut a[i], &mut b[0]);
            let up = right.entries.remove(0);
            cur.entries.push(std::mem::replace(&mut self.entries[i], up));
            if !right.is_leaf() {
                cur.children.push(right.children.remove(0));
            }
        } else {
            let l = if i > 0 { i - 1 } else { i };
            let right = self.children.remove(l + 1);
            let mid = self.entries.remove(l);
            let left = &mut self.children[l];
            left.entries.push(mid);
            left.entries.extend(right.entries);
            left.children.extend(right.children);
        }
    }

    fn check(&self, root: bool) -> Result<usize, String>
    where
        K: Debug,
    {
        if !(root || self.entries.len() >= MIN) || self.entries.len() > MAX {
            return Err(format!("{} keys in a node", self.entries.len()));
        }
        if let Some(w) = self.entries.windows(2).find(|w| w[0].0 >= w[1].0) {
            return Err(format!("{:?} before {:?}", w[0].0, w[1].0));
        }
        let mut depths = self.children.iter().map(|c| c.check(false));
        match depths.next() {
            None => Ok(1),
            Some(first) => {
                let first = first?;
                for d in depths {
                    if d? != first {
                        return Err("uneven depth".to_string());
                    }
                }
                Ok(first + 1)
            }
        }
    }

    fn visit<B>(&self, f: &mut impl FnMut(&K, &V, usize) -> ControlFlow<B>, depth: usize) -> ControlFlow<B> {
        for (i, (k, v)) in self.entries.iter().enumerate() {
            if let Some(c) = self.children.get(i) {
                c.visit(f, depth + 1)?;
            }
            f(k, v, depth)?;
        }
        match self.children.last() {
            Some(c) => c.visit(f, depth + 1),
            None => ControlFlow::Continue(()),
        }
    }
}

impl<K: Ord, V> BTree<K, V> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let Some(root) = self.root.as_mut() else {
            self.root = Some(Node::leaf((key, value)));
            self.len = 1;
            return None;
        };
        match root.insert(key, value) {
            Insert::Replaced(old) => return Some(old),
            Insert::Fit => {}
            Insert::Split(mid, right) => {
                let left = std::mem::replace(root, Node::leaf(mid));
                root.children.extend([left, right]);
            }
        }
        self.len += 1;
        None
    }
    pub fn get<Q: Ord + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let mut node = self.root.as_deref()?;
        loop {
            match node.search(key) {
                Ok(i) => return Some(&node.entries[i].1),
                Err(i) => node = node.children.get(i)?,
            }
        }
    }
    pub fn get_mut<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let mut node = self.root.as_deref_mut()?;
        loop {
            match node.search(key) {
                Ok(i) => return Some(&mut node.entries[i].1),
                Err(i) => node = node.children.get_mut(i)?,
            }
        }
    }
    pub fn remove<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let root = self.root.as_mut()?;
        let (_, v) = root.remove(key)?;
        self.len -= 1;
        if root.entries.is_empty() {
            self.root = self.root.take().and_then(|mut r| r.children.pop());
        }
        Some(v)
    }
    pub fn range<'a, Q, R>(&'a self, range: R) -> Range<'a, K, V, Q, R>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
        R: RangeBounds<Q>,
    {
        let mut stack = vec![];
        let mut cur = self.root.as_deref();
        while let Some(n) = cur {
            let i = match range.start_bound() {
                Bound::Unbounded => 0,
                Bound::Included(q) => n.entries.partition_point(|(k, _)| k.borrow() < q),
                Bound::Excluded(q) => n.entries.partition_point(|(k, _)| k.borrow() <= q),
            };
            stack.push((n, i));
            cur = n.children.get(i).map(|b| &**b);
        }
        Range { stack, range, _q: std::marker::PhantomData }
    }
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.range::<K, _>(..)
    }
    pub fn check(&self) -> Result<usize, String>
    where
        K: Debug,
    {
        let depth = self.root.as_ref().map_or(Ok(0), |r| r.check(true))?;
        let mut n = 0;
        if let Some(r) = &self.root {
            let _ = r.visit(&mut |_, _, _| { n += 1; ControlFlow::<()>::Continue(()) }, 0);
        }
        if n == self.len { Ok(depth) } else { Err(format!("{n} entries, but len is {}", self.len)) }
    }
}

pub struct Range<'a, K, V, Q: ?Sized, R> {
    stack: Vec<(&'a Node<K, V>, usize)>,
    range: R,
    _q: std::marker::PhantomData<fn(&Q)>,
}

impl<'a, K: Ord + Borrow<Q>, V, Q: Ord + ?Sized, R: RangeBounds<Q>> Iterator for Range<'a, K, V, Q, R> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (node, i) = self.stack.last_mut()?;
            let Some((k, v)) = node.entries.get(*i) else {
                self.stack.pop();
                continue;
            };
            let beyond = match self.range.end_bound() {
                Bound::Unbounded => false,
                Bound::Included(q) => k.borrow().cmp(q) == Ordering::Greater,
                Bound::Excluded(q) => k.borrow() >= q,
            };
            if beyond {
                self.stack.clear();
                return None;
            }
            *i += 1;
            let mut next = node.children.get(*i).map(Box::as_ref);
            while let Some(n) = next {
                self.stack.push((n, 0));
                next = n.children.first().map(Box::as_ref);
            }
            return Some((k, v));
        }
    }
}

impl<K: Ord + Borrow<Q>, V, Q: Ord + ?Sized + Debug> Index<&Q> for BTree<K, V> {
    type Output = V;
    fn index(&self, q: &Q) -> &V {
        self.get(q).unwrap_or_else(|| panic!("no entry for {q:?}"))
    }
}
impl<K: Ord, V> FromIterator<(K, V)> for BTree<K, V> {
    fn from_iter<T: IntoIterator<Item = (K, V)>>(it: T) -> Self {
        let mut t = BTree::new();
        for (k, v) in it {
            t.insert(k, v);
        }
        t
    }
}
impl<K: Ord + Debug, V: Debug> Debug for BTree<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

fn draw<K: Debug, V>(n: &Node<K, V>, depth: usize, out: &mut Vec<String>) {
    if out.len() <= depth {
        out.push(String::new());
    }
    let keys: Vec<String> = n.entries.iter().map(|(k, _)| format!("{k:?}")).collect();
    out[depth] += &format!("[{}]", keys.join(" "));
    n.children.iter().for_each(|c| draw(c, depth + 1, out));
}

fn main() {
    let mut t = BTree::new();
    for i in 0..30u32 {
        t.insert(i * 17 % 31, i);
    }
    let mut lines = vec![];
    draw(t.root.as_ref().unwrap(), 0, &mut lines);
    println!("{}\n{:?} levels, {} entries", lines.join("\n"), t.check(), t.len());
    println!("{:?} {:?}", t.get(&17), t.get(&14));
    println!("{:?} {:?}", t.insert(17, 100), t[&17]);
    println!("{:?}", t.range(5..=9).collect::<Vec<_>>());
    println!("{:?}", t.range((Bound::Excluded(26), Bound::Unbounded)).map(|(k, _)| k).collect::<Vec<_>>());
    println!("{:?} {:?}", t.range(40..).next(), t.range(..0).next());
    for k in (0..31).step_by(3) {
        let v = t.remove(&k);
        if let Err(e) = t.check() {
            println!("broken after removing {k}: {e}");
        }
        print!("{k}={v:?} ");
    }
    println!("\n{t:?}");

    let text = "it was the best of times it was the worst of times it was the age of wisdom it was the age of foolishness";
    let mut words: BTree<String, Vec<usize>> = BTree::new();
    for (i, w) in text.split(' ').enumerate() {
        match words.get_mut(w) {
            Some(v) => v.push(i),
            None => drop(words.insert(w.to_owned(), vec![i])),
        }
    }
    println!("{:#?}", words.range::<str, _>((Bound::Included("of"), Bound::Excluded("times"))).collect::<Vec<_>>());
    println!("{:?} {}", words["age"], words.len());
    words.root.as_ref().unwrap().visit(&mut |k, v, d| {
        if v.len() > 3 { ControlFlow::Break((k.clone(), d)) } else { ControlFlow::Continue(()) }
    }, 0).break_value().iter().for_each(|b| println!("first frequent word {b:?}"));

    // compare against the standard map under a long random run
    let mut model = std::collections::BTreeMap::new();
    let mut t: BTree<i16, u32> = BTree::new();
    let mut seed = 99u32;
    let mut depth = 0;
    for step in 0..3000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = (seed >> 16) as i16 % 200;
        if seed >> 8 & 7 < if step < 1500 { 5 } else { 3 } {
            assert_eq!(t.insert(key, step), model.insert(key, step));
        } else {
            assert_eq!(t.remove(&key), model.remove(&key));
        }
        if step % 50 == 0 {
            depth = depth.max(t.check().unwrap());
            assert!(t.iter().eq(model.iter()));
            assert!(t.range(-50..50).eq(model.range(-50..50)), "ranges differ at {step}");
        }
    }
    println!("{} entries left, depth up to {depth}, sum {}", t.len(), t.iter().map(|(k, _)| *k as i32).sum::<i32>());
    let keys: Vec<i16> = model.into_keys().collect();
    keys.iter().rev().for_each(|k| assert!(t.remove(k).is_some()));
    println!("{:?} {:?} {}", t, t.check(), t.root.is_none());
    let zoo: BTree<&str, char> = [("ant", 'a'), ("bee", 'b')].into_iter().collect();
    println!("{}", zoo["cat"]);
}
