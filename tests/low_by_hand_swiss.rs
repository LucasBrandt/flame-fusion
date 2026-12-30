// Written by hand, as such things are in the wild.
// An open-addressing table with control bytes, and an interner that hands out &'static-like pointers.
use std::{
    alloc::{self, Layout},
    borrow::Borrow,
    fmt::Debug,
    hash::{Hash, Hasher},
    marker::PhantomData,
    mem,
    ptr::{self, NonNull},
};
const EMPTY: u8 = 0xff;
const GONE: u8 = 0x80;
struct Fnv(u64);
impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        for x in b {
            self.0 = (self.0 ^ *x as u64).wrapping_mul(0x100000001b3);
        }
    }
}
fn hash<T: Hash + ?Sized>(x: &T) -> u64 {
    let mut h = Fnv(0xcbf29ce484222325);
    x.hash(&mut h);
    h.finish()
}
struct Table<K, V> {
    ctrl: NonNull<u8>,
    mask: usize,
    items: usize,
    left: usize,
    _m: PhantomData<(K, V)>,
}
impl<K: Hash + Eq, V> Table<K, V> {
    fn layout(n: usize) -> (Layout, usize) {
        let (l, at) = Layout::array::<(K, V)>(n)
            .unwrap()
            .extend(Layout::array::<u8>(n + 8).unwrap())
            .unwrap();
        (l, at)
    }
    fn with(n: usize) -> Self {
        let n = n.next_power_of_two().max(8);
        let (l, at) = Self::layout(n);
        unsafe {
            let p = alloc::alloc(l);
            let c = p.add(at);
            c.write_bytes(EMPTY, n + 8);
            Table {
                ctrl: NonNull::new_unchecked(c),
                mask: n - 1,
                items: 0,
                left: n * 7 / 8,
                _m: PhantomData,
            }
        }
    }
    fn slot(&self, i: usize) -> *mut (K, V) {
        unsafe { self.ctrl.as_ptr().cast::<(K, V)>().sub(i + 1) }
    }
    unsafe fn group(&self, i: usize) -> u64 {
        unsafe { self.ctrl.as_ptr().add(i).cast::<u64>().read_unaligned() }
    }
    unsafe fn set(&mut self, i: usize, b: u8) {
        unsafe {
            *self.ctrl.as_ptr().add(i) = b;
            if i < 8 {
                *self.ctrl.as_ptr().add(self.mask + 1 + i) = b;
            }
        }
    }
    fn find<Q: Hash + Eq + ?Sized>(&self, k: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
    {
        let h = hash(k);
        let tag = (h >> 57) as u8;
        let mut at = h as usize & self.mask;
        let mut step = 0;
        loop {
            let g = unsafe { self.group(at) };
            let x = g ^ (0x0101010101010101 * tag as u64);
            let mut hits = x.wrapping_sub(0x0101010101010101) & !x & 0x8080808080808080;
            while hits != 0 {
                let i = (at + hits.trailing_zeros() as usize / 8) & self.mask;
                if unsafe { (*self.slot(i)).0.borrow() == k } {
                    return Some(i);
                }
                hits &= hits - 1;
            }
            if g & (g << 1) & 0x8080808080808080 != 0 {
                return None;
            }
            step += 8;
            at = (at + step) & self.mask;
        }
    }
    fn free(&self, h: u64) -> usize {
        let mut at = h as usize & self.mask;
        let mut step = 0;
        loop {
            let g = unsafe { self.group(at) } & 0x8080808080808080;
            if g != 0 {
                return (at + g.trailing_zeros() as usize / 8) & self.mask;
            }
            step += 8;
            at = (at + step) & self.mask;
        }
    }
    fn insert(&mut self, k: K, v: V) -> Option<V> {
        if let Some(i) = self.find(&k) {
            return Some(mem::replace(unsafe { &mut (*self.slot(i)).1 }, v));
        }
        if self.left == 0 {
            let mut new = Self::with((self.items + 1) * 2);
            for i in 0..=self.mask {
                unsafe {
                    if *self.ctrl.as_ptr().add(i) & 0x80 == 0 {
                        let (k, v) = self.slot(i).read();
                        let h = hash(&k);
                        let at = new.free(h);
                        new.set(at, (h >> 57) as u8);
                        new.slot(at).write((k, v));
                        new.items += 1;
                        new.left -= 1;
                    }
                }
            }
            self.items = 0;
            let (l, at) = Self::layout(self.mask + 1);
            unsafe { alloc::dealloc(self.ctrl.as_ptr().sub(at), l) };
            let old = mem::replace(self, new);
            mem::forget(old);
        }
        let h = hash(&k);
        let i = self.free(h);
        unsafe {
            if *self.ctrl.as_ptr().add(i) == EMPTY {
                self.left -= 1;
            }
            self.set(i, (h >> 57) as u8);
            self.slot(i).write((k, v));
        }
        self.items += 1;
        None
    }
    fn remove<Q: Hash + Eq + ?Sized>(&mut self, k: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let i = self.find(k)?;
        unsafe {
            self.set(i, GONE);
            self.items -= 1;
            Some(self.slot(i).read().1)
        }
    }
    fn get<Q: Hash + Eq + ?Sized>(&self, k: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.find(k).map(|i| unsafe { &(*self.slot(i)).1 })
    }
    fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        (0..=self.mask)
            .filter(|i| unsafe { *self.ctrl.as_ptr().add(*i) & 0x80 == 0 })
            .map(|i| unsafe {
                let p = &*self.slot(i);
                (&p.0, &p.1)
            })
    }
}
impl<K, V> Drop for Table<K, V> {
    fn drop(&mut self) {
        unsafe {
            for i in 0..=self.mask {
                if *self.ctrl.as_ptr().add(i) & 0x80 == 0 && self.items > 0 {
                    ptr::drop_in_place(self.ctrl.as_ptr().cast::<(K, V)>().sub(i + 1));
                }
            }
            let (l, at) = Layout::array::<(K, V)>(self.mask + 1)
                .unwrap()
                .extend(Layout::array::<u8>(self.mask + 9).unwrap())
                .unwrap();
            alloc::dealloc(self.ctrl.as_ptr().sub(at), l);
        }
    }
}
struct Interner {
    chunks: Vec<*mut [u8]>,
    used: usize,
    all: Vec<*const str>,
}
impl Drop for Interner {
    fn drop(&mut self) {
        for c in &self.chunks {
            drop(unsafe { Box::from_raw(*c) });
        }
    }
}
impl Interner {
    fn add(&mut self, s: &str) -> &'static str {
        if let Some(p) = self.all.iter().find(|p| unsafe { &***p } == s) {
            return unsafe { &**p };
        }
        if self.chunks.last().is_none_or(|c| c.len() - self.used < s.len()) {
            self.chunks.push(Box::into_raw(vec![0; 16.max(s.len())].into_boxed_slice()));
            self.used = 0;
        }
        let at = self.used;
        self.used += s.len();
        let c = *self.chunks.last().unwrap();
        let t = unsafe {
            let p = c.cast::<u8>().add(at);
            ptr::copy_nonoverlapping(s.as_ptr(), p, s.len());
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(p, s.len()))
        };
        self.all.push(t);
        unsafe { &*(t as *const str) }
    }
}
fn show<K: Debug + Hash + Eq + Ord, V: Debug>(t: &Table<K, V>) {
    let mut l: Vec<_> = t.iter().collect();
    l.sort_by(|a, b| a.0.cmp(b.0));
    println!("{} {:?}", t.items, l);
}
fn main() {
    let mut t: Table<String, i32> = Table::with(4);
    for i in 0..20 {
        t.insert(format!("k{}", i * 7 % 23), i);
    }
    show(&t);
    println!("{:?} {:?} {:?}", t.insert("k7".into(), 100), t.get("k7"), t.get("zz"));
    for i in (0..23).step_by(3) {
        print!("{:?} ", t.remove(format!("k{i}").as_str()));
    }
    println!();
    show(&t);
    for i in 0..5 {
        t.insert(format!("k{i}"), -i);
    }
    show(&t);
    let mut n: Table<u64, (u8, String)> = Table::with(0);
    for i in 0..40u64 {
        n.insert(i * i, (i as u8, "x".repeat(i as usize % 3)));
    }
    println!("{} {:?}", n.items, n.get(&81));
    println!("{:?}", n.remove(&1521));
    println!("{:?} {}", n.get(&1521), n.mask);
    let mut s = Interner {
        chunks: vec![],
        used: 0,
        all: vec![],
    };
    let l: Vec<&str> = "the quick the brown fox quick jumped over the extraordinarily-long-word fox"
        .split(' ')
        .map(|w| s.add(w))
        .collect();
    println!("{:?} {} {}", l, s.all.len(), s.chunks.len());
    println!("{} {} {}", ptr::eq(l[0], l[2]), ptr::eq(l[1], l[5]), l[0].as_ptr() == l[3].as_ptr());
    println!("{}", unsafe { l[1].as_ptr().offset_from(l[0].as_ptr()) });
}
