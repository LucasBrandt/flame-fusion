//! LRU cache on an intrusive doubly linked list of raw pointers.

use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt::{self, Debug};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::mem::{ManuallyDrop, MaybeUninit};
use std::ptr::{self, NonNull};

struct Node<K, V> {
    key: MaybeUninit<K>,
    value: MaybeUninit<V>,
    prev: *mut Node<K, V>,
    next: *mut Node<K, V>,
}

/// Points at the key inside a node, so the map does not have to own a second copy.
struct KeyRef<K>(*const K);

impl<K: Hash> Hash for KeyRef<K> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        unsafe { (*self.0).hash(h) }
    }
}
impl<K: PartialEq> PartialEq for KeyRef<K> {
    fn eq(&self, other: &Self) -> bool {
        unsafe { *self.0 == *other.0 }
    }
}
impl<K: Eq> Eq for KeyRef<K> {}

#[repr(transparent)]
struct Lookup<Q: ?Sized>(Q);

impl<Q: ?Sized + Hash> Hash for Lookup<Q> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.hash(h)
    }
}
impl<Q: ?Sized + PartialEq> PartialEq for Lookup<Q> {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<Q: ?Sized + Eq> Eq for Lookup<Q> {}

impl<Q: ?Sized> Lookup<Q> {
    fn new(q: &Q) -> &Self {
        // SAFETY: repr(transparent)
        unsafe { &*(q as *const Q as *const Self) }
    }
}

impl<K: Borrow<Q>, Q: ?Sized> Borrow<Lookup<Q>> for KeyRef<K> {
    fn borrow(&self) -> &Lookup<Q> {
        Lookup::new(unsafe { (*self.0).borrow() })
    }
}

pub struct LruCache<K, V> {
    map: HashMap<KeyRef<K>, NonNull<Node<K, V>>>,
    cap: usize,
    /// sentinel: sentinel.next is the most recent entry, sentinel.prev the oldest
    sentinel: *mut Node<K, V>,
    hits: u64,
    misses: u64,
}

impl<K: Hash + Eq, V> LruCache<K, V> {
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0, "capacity must be positive");
        let sentinel = Box::into_raw(Box::new(Node {
            key: MaybeUninit::uninit(),
            value: MaybeUninit::uninit(),
            prev: ptr::null_mut(),
            next: ptr::null_mut(),
        }));
        unsafe {
            (*sentinel).prev = sentinel;
            (*sentinel).next = sentinel;
        }
        LruCache { map: HashMap::with_capacity(cap), cap, sentinel, hits: 0, misses: 0 }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    unsafe fn detach(node: *mut Node<K, V>) {
        unsafe {
            (*(*node).prev).next = (*node).next;
            (*(*node).next).prev = (*node).prev;
        }
    }

    unsafe fn attach_front(&mut self, node: *mut Node<K, V>) {
        unsafe {
            let first = (*self.sentinel).next;
            (*node).prev = self.sentinel;
            (*node).next = first;
            (*first).prev = node;
            (*self.sentinel).next = node;
        }
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some(&node) = self.map.get(&KeyRef(&key)) {
            let node = node.as_ptr();
            unsafe {
                Self::detach(node);
                self.attach_front(node);
                let old = std::mem::replace((*node).value.assume_init_mut(), value);
                return Some((key, old));
            }
        }
        let evicted = if self.map.len() == self.cap { self.pop_oldest() } else { None };
        let node = Box::leak(Box::new(Node {
            key: MaybeUninit::new(key),
            value: MaybeUninit::new(value),
            prev: ptr::null_mut(),
            next: ptr::null_mut(),
        }));
        let key_ref = KeyRef(node.key.as_ptr());
        let node = NonNull::from(node);
        self.map.insert(key_ref, node);
        unsafe { self.attach_front(node.as_ptr()) };
        evicted
    }

    pub fn get<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        match self.map.get(Lookup::new(key)) {
            Some(&node) => {
                self.hits += 1;
                let node = node.as_ptr();
                unsafe {
                    Self::detach(node);
                    self.attach_front(node);
                    Some((*node).value.assume_init_mut())
                }
            }
            None => {
                self.misses += 1;
                None
            }
        }
    }

    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let node = self.map.remove(Lookup::new(key))?;
        unsafe {
            Self::detach(node.as_ptr());
            let Node { key, value, .. } = *Box::from_raw(node.as_ptr());
            drop(key.assume_init());
            Some(value.assume_init())
        }
    }

    pub fn pop_oldest(&mut self) -> Option<(K, V)> {
        let last = unsafe { (*self.sentinel).prev };
        if last == self.sentinel {
            return None;
        }
        unsafe {
            self.map.remove(&KeyRef((*last).key.as_ptr()));
            Self::detach(last);
            let node = Box::from_raw(last);
            Some((node.key.assume_init_read(), node.value.assume_init_read()))
        }
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        unsafe { Iter { front: (*self.sentinel).next, back: (*self.sentinel).prev, left: self.len(), _own: PhantomData } }
    }
}

pub struct Iter<'a, K, V> {
    front: *const Node<K, V>,
    back: *const Node<K, V>,
    left: usize,
    _own: PhantomData<&'a (K, V)>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        unsafe {
            let n = &*self.front;
            self.front = n.next;
            Some((n.key.assume_init_ref(), n.value.assume_init_ref()))
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

impl<K, V> DoubleEndedIterator for Iter<'_, K, V> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.left = self.left.checked_sub(1)?;
        let n = unsafe { self.back.as_ref() }?;
        self.back = n.prev;
        unsafe { Some((n.key.assume_init_ref(), n.value.assume_init_ref())) }
    }
}
impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}

impl<'a, K: Hash + Eq, V> IntoIterator for &'a LruCache<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<K: Debug + Hash + Eq, V: Debug> Debug for LruCache<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self).finish()
    }
}

impl<K, V> Drop for LruCache<K, V> {
    fn drop(&mut self) {
        unsafe {
            let mut cur = (*self.sentinel).next;
            while cur != self.sentinel {
                let mut node = Box::from_raw(cur);
                cur = node.next;
                node.key.assume_init_drop();
                node.value.assume_init_drop();
            }
            drop(Box::from_raw(self.sentinel));
        }
    }
}

#[derive(Debug)]
struct Noisy(&'static str, u32);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  ~{}{}", self.0, self.1);
    }
}

/// Fixed-size inline storage with manual drops.
struct Ring<T, const N: usize> {
    slots: [MaybeUninit<T>; N],
    head: usize,
    len: usize,
}

impl<T, const N: usize> Ring<T, N> {
    fn new() -> Self {
        Ring { slots: [const { MaybeUninit::uninit() }; N], head: 0, len: 0 }
    }
    fn push(&mut self, v: T) -> Option<T> {
        let at = (self.head + self.len) % N;
        if self.len == N {
            let old = std::mem::replace(&mut self.slots[at], MaybeUninit::new(v));
            self.head = (self.head + 1) % N;
            Some(unsafe { old.assume_init() })
        } else {
            self.slots[at].write(v);
            self.len += 1;
            None
        }
    }
    fn iter(&self) -> impl Iterator<Item = &T> {
        (0..self.len).map(move |i| unsafe { &*self.slots.as_ptr().add((self.head + i) % N).cast::<T>() })
    }
}
impl<T, const N: usize> Drop for Ring<T, N> {
    fn drop(&mut self) {
        for i in 0..self.len {
            unsafe { ptr::drop_in_place(self.slots[(self.head + i) % N].as_mut_ptr()) }
        }
    }
}

fn main() {
    let mut c: LruCache<String, u32> = LruCache::new(3);
    for (i, w) in "one two three two four one".split(' ').enumerate() {
        let out = c.put(w.to_string(), i as u32);
        println!("put {w:<6}{out:?} -> {c:?}");
    }
    if let Some(v) = c.get("two") {
        *v += 100;
    }
    println!("{:?}", c.get("three"));
    println!("{:?} {:?}", c.remove("four"), c.remove("four"));
    println!("{c:#?}");
    println!("forward {:?}", c.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>());
    println!("reverse {:?}", c.iter().rev().map(|(k, v)| format!("{k}{v}")).collect::<Vec<_>>());
    println!("len {} hits {} misses {}", c.iter().len(), c.hits, c.misses);
    while let Some((k, v)) = c.pop_oldest() {
        println!("oldest {k} {v}");
    }

    println!("drops:");
    let mut d = LruCache::new(2);
    for i in 0..4 {
        drop(d.put(i % 3, Noisy("v", i)));
        println!("  after {i}: {:?}", d.iter().map(|(k, _)| *k).collect::<Vec<u32>>());
    }
    let kept = d.remove(&2).map(ManuallyDrop::new);
    println!("  kept {:?}", kept.as_ref().map(|n| n.1));
    drop(d);
    println!("  cache gone");

    let mut r = Ring::<Noisy, 3>::new();
    for i in 0..5 {
        if let Some(old) = r.push(Noisy("r", i)) {
            println!("  overwrote {old:?}");
        }
    }
    println!("  {:?}", r.iter().map(|n| n.1).collect::<Vec<_>>());
    drop(r);

    let mut fib: LruCache<u64, u64> = LruCache::new(4);
    fn go(n: u64, memo: &mut LruCache<u64, u64>) -> u64 {
        if n < 2 {
            return n;
        }
        if let Some(&mut v) = memo.get(&n) {
            return v;
        }
        let v = go(n - 1, memo) + go(n - 2, memo);
        memo.put(n, v);
        v
    }
    println!("fib {} with {} hits, {} misses", go(60, &mut fib), fib.hits, fib.misses);
    let _: LruCache<u8, u8> = LruCache::new(0);
}
