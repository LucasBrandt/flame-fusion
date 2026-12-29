// exit: 101
//! A vector written from scratch on the global allocator, with drain, retain and panic safety.

use std::alloc::{self, Layout};
use std::cell::Cell;
use std::fmt;
use std::marker::PhantomData;
use std::mem;
use std::ops::{Bound, Deref, DerefMut, RangeBounds};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::{self, NonNull};

struct RawBuf<T> {
    ptr: NonNull<T>,
    cap: usize,
}

impl<T> RawBuf<T> {
    const fn new() -> Self {
        let cap = if mem::size_of::<T>() == 0 { usize::MAX } else { 0 };
        RawBuf { ptr: NonNull::dangling(), cap }
    }

    fn grow(&mut self) {
        assert!(mem::size_of::<T>() != 0, "capacity overflow");
        let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };
        let layout = Layout::array::<T>(new_cap).unwrap();
        let raw = if self.cap == 0 {
            unsafe { alloc::alloc(layout) }
        } else {
            let old = Layout::array::<T>(self.cap).unwrap();
            unsafe { alloc::realloc(self.ptr.as_ptr().cast(), old, layout.size()) }
        };
        self.ptr = match NonNull::new(raw as *mut T) {
            Some(p) => p,
            None => alloc::handle_alloc_error(layout),
        };
        self.cap = new_cap;
    }
}

impl<T> Drop for RawBuf<T> {
    fn drop(&mut self) {
        if self.cap != 0 && mem::size_of::<T>() != 0 {
            unsafe { alloc::dealloc(self.ptr.as_ptr().cast(), Layout::array::<T>(self.cap).unwrap()) }
        }
    }
}

pub struct MyVec<T> {
    buf: RawBuf<T>,
    len: usize,
}

unsafe impl<T: Send> Send for MyVec<T> {}

impl<T> MyVec<T> {
    pub const fn new() -> Self {
        MyVec { buf: RawBuf::new(), len: 0 }
    }
    fn ptr(&self) -> *mut T {
        self.buf.ptr.as_ptr()
    }
    pub fn push(&mut self, v: T) {
        if self.len == self.buf.cap {
            self.buf.grow();
        }
        unsafe { self.ptr().add(self.len).write(v) };
        self.len += 1;
    }
    pub fn pop(&mut self) -> Option<T> {
        (self.len > 0).then(|| {
            self.len -= 1;
            unsafe { self.ptr().add(self.len).read() }
        })
    }
    pub fn insert(&mut self, i: usize, v: T) {
        assert!(i <= self.len, "insertion index (is {i}) should be <= len (is {})", self.len);
        if self.len == self.buf.cap {
            self.buf.grow();
        }
        unsafe {
            let at = self.ptr().add(i);
            ptr::copy(at, at.offset(1), self.len - i);
            ptr::write(at, v);
        }
        self.len += 1;
    }
    pub fn remove(&mut self, i: usize) -> T {
        assert!(i < self.len, "index out of bounds");
        unsafe {
            self.len -= 1;
            let at = self.ptr().add(i);
            let v = at.read();
            at.copy_from(at.add(1), self.len - i);
            v
        }
    }
    pub fn swap_remove(&mut self, i: usize) -> Option<T> {
        if i >= self.len {
            return None;
        }
        let last = self.len - 1;
        unsafe { ptr::swap(self.ptr().add(i), self.ptr().add(last)) };
        self.pop()
    }
    pub fn truncate(&mut self, n: usize) {
        if n < self.len {
            let tail = ptr::slice_from_raw_parts_mut(unsafe { self.ptr().add(n) }, self.len - n);
            self.len = n;
            unsafe { ptr::drop_in_place(tail) };
        }
    }
    /// Keeps going correctly when `f` panics: whatever was not visited stays in the vector.
    pub fn retain(&mut self, mut f: impl FnMut(&T) -> bool) {
        struct Guard<'a, T> {
            v: &'a mut MyVec<T>,
            seen: usize,
            kept: usize,
            total: usize,
        }
        impl<T> Drop for Guard<'_, T> {
            fn drop(&mut self) {
                unsafe {
                    let p = self.v.ptr();
                    ptr::copy(p.add(self.seen), p.add(self.kept), self.total - self.seen);
                }
                self.v.len = self.kept + self.total - self.seen;
            }
        }
        let total = mem::replace(&mut self.len, 0);
        let mut g = Guard { v: self, seen: 0, kept: 0, total };
        while g.seen < g.total {
            let cur = unsafe { &mut *g.v.ptr().add(g.seen) };
            let keep = f(cur);
            g.seen += 1;
            unsafe {
                if keep {
                    ptr::copy(cur, g.v.ptr().add(g.kept), 1);
                    g.kept += 1;
                } else {
                    ptr::drop_in_place(cur);
                }
            }
        }
    }
    pub fn drain<R: RangeBounds<usize>>(&mut self, range: R) -> Drain<'_, T> {
        let start = match range.start_bound() {
            Bound::Included(&n) => n,
            Bound::Excluded(&n) => n + 1,
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&n) => n + 1,
            Bound::Excluded(&n) => n,
            Bound::Unbounded => self.len,
        };
        assert!(start <= end && end <= self.len, "range {start}..{end} out of {}", self.len);
        let tail = self.len - end;
        self.len = start;
        Drain { next: start, end, tail, vec: NonNull::from(self), _marker: PhantomData }
    }
}

pub struct Drain<'a, T> {
    next: usize,
    end: usize,
    tail: usize,
    vec: NonNull<MyVec<T>>,
    _marker: PhantomData<&'a mut MyVec<T>>,
}

impl<T> Iterator for Drain<'_, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.next == self.end {
            return None;
        }
        self.next += 1;
        Some(unsafe { self.vec.as_ref().ptr().add(self.next - 1).read() })
    }
}

impl<T> Drop for Drain<'_, T> {
    fn drop(&mut self) {
        self.by_ref().for_each(drop);
        unsafe {
            let v = self.vec.as_mut();
            ptr::copy(v.ptr().add(self.end), v.ptr().add(v.len), self.tail);
            v.len += self.tail;
        }
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        self.truncate(0);
    }
}
impl<T> Deref for MyVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.ptr(), self.len) }
    }
}
impl<T> DerefMut for MyVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr(), self.len) }
    }
}
impl<T: fmt::Debug> fmt::Debug for MyVec<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
impl<T> Extend<T> for MyVec<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) {
        it.into_iter().for_each(|x| self.push(x));
    }
}
impl<T> FromIterator<T> for MyVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut v = MyVec::new();
        v.extend(it);
        v
    }
}
impl<T: Clone> Clone for MyVec<T> {
    fn clone(&self) -> Self {
        self.iter().cloned().collect()
    }
}

pub struct IntoIter<T> {
    _buf: RawBuf<T>,
    start: *const T,
    left: usize,
}

impl<T> IntoIterator for MyVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        let this = mem::ManuallyDrop::new(self);
        IntoIter { start: this.ptr(), left: this.len, _buf: unsafe { ptr::read(&this.buf) } }
    }
}
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.left = self.left.checked_sub(1)?;
        unsafe {
            let v = self.start.read();
            self.start = self.start.add(1);
            Some(v)
        }
    }
}
impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        for _ in &mut *self {}
    }
}

thread_local! {
    static ALIVE: Cell<i32> = const { Cell::new(0) };
}

struct Tracked(String);
impl Tracked {
    fn new(s: &str) -> Self {
        ALIVE.with(|a| a.set(a.get() + 1));
        Tracked(s.to_string())
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        if self.0 == "bomb" {
            panic!("cannot clone a bomb");
        }
        Tracked::new(&self.0)
    }
}
impl Drop for Tracked {
    fn drop(&mut self) {
        ALIVE.set(ALIVE.get() - 1);
    }
}
impl fmt::Debug for Tracked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn alive() -> i32 {
    ALIVE.with(Cell::get)
}

fn main() {
    let mut v: MyVec<u32> = (1..=6).collect();
    v.insert(0, 100);
    v.insert(7, 200);
    v.insert(3, 300);
    println!("{v:?} len {} cap {}", v.len(), v.buf.cap);
    println!("{} {:?} {:?}", v.remove(1), v.swap_remove(0), v.swap_remove(99));
    v.sort_unstable();
    v.reverse();
    println!("{v:?} {:?} {:?}", v.first(), v.iter().position(|&x| x == 5));
    if let [a, .., z] = &mut v[..] {
        mem::swap(a, z);
    }
    v[1] += 1;
    println!("{:?} {:?}", v.drain(1..=3).collect::<Vec<_>>(), v);

    let mut t: MyVec<Tracked> = "a b c d e f g h".split(' ').map(Tracked::new).collect();
    println!("alive {}", alive());
    {
        let mut d = t.drain(2..6);
        println!("first drained {:?}, alive {}", d.next(), alive());
    }
    println!("{t:?} alive {}", alive());
    t.retain(|x| x.0 != "b");
    println!("{t:?} alive {}", alive());
    let copy = t.clone();
    println!("{copy:?} alive {}", alive());
    let mut it = copy.into_iter();
    println!("{:?} {:?}", it.next(), it.next());
    drop(it);
    println!("alive {}", alive());

    std::panic::set_hook(Box::new(|i| println!("  panic: {}", i.payload().downcast_ref::<&str>().unwrap_or(&"(formatted)"))));
    t.push(Tracked::new("bomb"));
    t.push(Tracked::new("z"));
    let r = catch_unwind(|| t.clone().len());
    println!("clone failed: {} alive {}", r.is_err(), alive());
    let mut n = 0;
    let r = catch_unwind(AssertUnwindSafe(|| {
        t.retain(|x| {
            n += 1;
            if x.0 == "bomb" { panic!("no") }
            n % 2 == 0
        })
    }));
    println!("{:?} {t:?} alive {}", r.unwrap_err().downcast::<&str>(), alive());
    println!("{}", catch_unwind(AssertUnwindSafe(|| t.insert(9, Tracked::new("y")))).is_err());
    println!("{:?} alive {}", t, alive());
    t.truncate(1);
    println!("{:?} alive {}", t, alive());
    drop(t);
    println!("alive {}", alive());

    let mut units = MyVec::new();
    for _ in 0..1000 {
        units.push(());
    }
    println!("{} units, cap is max {}", units.len(), units.buf.cap == usize::MAX);
    println!("{}", units.into_iter().count());
    let nested: MyVec<MyVec<u8>> = (0..4).map(|n| (0..n).collect()).collect();
    println!("{nested:?} {}", nested.iter().map(|x| x.len()).sum::<usize>());
    let handle = std::thread::spawn(move || nested.into_iter().flatten().map(u32::from).sum::<u32>());
    println!("{}", handle.join().unwrap());
    let _ = std::panic::take_hook();
    v.drain(2..9);
}
