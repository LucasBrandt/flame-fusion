use std::alloc::{self, Layout};
use std::marker::PhantomData;
use std::mem;
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};

struct RawVec<T> { ptr: NonNull<T>, cap: usize }
unsafe impl<T: Send> Send for RawVec<T> {}
unsafe impl<T: Sync> Sync for RawVec<T> {}
impl<T> RawVec<T> {
    fn new() -> Self {
        let cap = if mem::size_of::<T>() == 0 { usize::MAX } else { 0 };
        RawVec { ptr: NonNull::dangling(), cap }
    }
    fn grow(&mut self) {
        assert!(mem::size_of::<T>() != 0, "capacity overflow");
        let (new_cap, new_layout) = if self.cap == 0 {
            (1, Layout::array::<T>(1))
        } else {
            let new_cap = 2 * self.cap;
            let new_layout = Layout::array::<T>(new_cap);
            (new_cap, new_layout)
        };
        let new_layout = new_layout.expect("Allocation too large");
        let new_ptr = if self.cap == 0 {
            unsafe { alloc::alloc(new_layout) }
        } else {
            let old_layout = Layout::array::<T>(self.cap).unwrap();
            let old_ptr = self.ptr.as_ptr() as *mut u8;
            unsafe { alloc::realloc(old_ptr, old_layout, new_layout.size()) }
        };
        self.ptr = match NonNull::new(new_ptr as *mut T) {
            Some(p) => p,
            None => alloc::handle_alloc_error(new_layout),
        };
        self.cap = new_cap;
    }
}
impl<T> Drop for RawVec<T> {
    fn drop(&mut self) {
        let elem_size = mem::size_of::<T>();
        if self.cap != 0 && elem_size != 0 {
            unsafe { alloc::dealloc(self.ptr.as_ptr() as *mut u8, Layout::array::<T>(self.cap).unwrap()); }
        }
    }
}
pub struct Vec2<T> { buf: RawVec<T>, len: usize }
impl<T> Vec2<T> {
    fn ptr(&self) -> *mut T { self.buf.ptr.as_ptr() }
    fn cap(&self) -> usize { self.buf.cap }
    pub fn new() -> Self { Vec2 { buf: RawVec::new(), len: 0 } }
    pub fn push(&mut self, elem: T) {
        if self.len == self.cap() { self.buf.grow(); }
        unsafe { ptr::write(self.ptr().add(self.len), elem); }
        self.len += 1;
    }
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 { None } else { self.len -= 1; unsafe { Some(ptr::read(self.ptr().add(self.len))) } }
    }
    pub fn insert(&mut self, index: usize, elem: T) {
        assert!(index <= self.len, "index out of bounds");
        if self.len == self.cap() { self.buf.grow(); }
        unsafe {
            ptr::copy(self.ptr().add(index), self.ptr().add(index + 1), self.len - index);
            ptr::write(self.ptr().add(index), elem);
        }
        self.len += 1;
    }
    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "index out of bounds");
        unsafe {
            self.len -= 1;
            let result = ptr::read(self.ptr().add(index));
            ptr::copy(self.ptr().add(index + 1), self.ptr().add(index), self.len - index);
            result
        }
    }
    pub fn drain(&mut self) -> Drain<'_, T> {
        let iter = unsafe { RawValIter::new(&self) };
        self.len = 0;
        Drain { iter, vec: PhantomData }
    }
}
impl<T> Drop for Vec2<T> { fn drop(&mut self) { while let Some(_) = self.pop() {} } }
impl<T> Deref for Vec2<T> { type Target = [T]; fn deref(&self) -> &[T] { unsafe { std::slice::from_raw_parts(self.ptr(), self.len) } } }
impl<T> DerefMut for Vec2<T> { fn deref_mut(&mut self) -> &mut [T] { unsafe { std::slice::from_raw_parts_mut(self.ptr(), self.len) } } }
impl<T> IntoIterator for Vec2<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        let (iter, buf) = unsafe { (RawValIter::new(&self), ptr::read(&self.buf)) };
        mem::forget(self);
        IntoIter { iter, _buf: buf }
    }
}
struct RawValIter<T> { start: *const T, end: *const T }
impl<T> RawValIter<T> {
    unsafe fn new(slice: &[T]) -> Self {
        RawValIter {
            start: slice.as_ptr(),
            end: if mem::size_of::<T>() == 0 {
                ((slice.as_ptr() as usize) + slice.len()) as *const _
            } else if slice.len() == 0 { slice.as_ptr() } else { slice.as_ptr().add(slice.len()) },
        }
    }
}
impl<T> Iterator for RawValIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.start == self.end { None } else {
            unsafe {
                if mem::size_of::<T>() == 0 {
                    self.start = (self.start as usize + 1) as *const _;
                    Some(ptr::read(NonNull::<T>::dangling().as_ptr()))
                } else {
                    let old_ptr = self.start;
                    self.start = self.start.offset(1);
                    Some(ptr::read(old_ptr))
                }
            }
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let elem_size = mem::size_of::<T>();
        let len = (self.end as usize - self.start as usize) / if elem_size == 0 { 1 } else { elem_size };
        (len, Some(len))
    }
}
impl<T> DoubleEndedIterator for RawValIter<T> {
    fn next_back(&mut self) -> Option<T> {
        if self.start == self.end { None } else {
            unsafe {
                if mem::size_of::<T>() == 0 {
                    self.end = (self.end as usize - 1) as *const _;
                    Some(ptr::read(NonNull::<T>::dangling().as_ptr()))
                } else {
                    self.end = self.end.offset(-1);
                    Some(ptr::read(self.end))
                }
            }
        }
    }
}
pub struct IntoIter<T> { _buf: RawVec<T>, iter: RawValIter<T> }
impl<T> Iterator for IntoIter<T> { type Item = T; fn next(&mut self) -> Option<T> { self.iter.next() } fn size_hint(&self) -> (usize, Option<usize>) { self.iter.size_hint() } }
impl<T> DoubleEndedIterator for IntoIter<T> { fn next_back(&mut self) -> Option<T> { self.iter.next_back() } }
impl<T> Drop for IntoIter<T> { fn drop(&mut self) { for _ in &mut *self {} } }
pub struct Drain<'a, T: 'a> { vec: PhantomData<&'a mut Vec2<T>>, iter: RawValIter<T> }
impl<'a, T> Iterator for Drain<'a, T> { type Item = T; fn next(&mut self) -> Option<T> { self.iter.next() } fn size_hint(&self) -> (usize, Option<usize>) { self.iter.size_hint() } }
impl<'a, T> Drop for Drain<'a, T> { fn drop(&mut self) { for _ in &mut *self {} } }

struct Loud(i32);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let mut v = Vec2::new();
    for i in 0..5 { v.push(i * 10); }
    v.insert(2, 99);
    println!("{:?} {} {}", &v[..], v.len(), v.cap());
    println!("{} {:?}", v.remove(0), v.iter().sum::<i32>());
    v[1] = 7;
    for x in v.iter_mut() { *x += 1; }
    println!("{:?} {:?} {:?}", v.pop(), v.first(), v.iter().max());
    v.sort();
    println!("{:?}", v.to_vec());
    let mut s = Vec2::new();
    for w in ["a", "bb", "ccc"] { s.push(w.to_string()); }
    s[1].push('!');
    println!("{:?} {}", s.pop(), s.join("-"));
    let mut it = s.into_iter();
    println!("{:?} {:?} {:?}", it.next_back(), it.next(), it.next());
    let mut l = Vec2::new();
    for i in 0..4 { l.push(Loud(i)); }
    let gone = l.remove(1);
    println!("removed {}", gone.0);
    drop(gone);
    { let mut d = l.drain(); let first = d.next(); println!("drained {}", first.as_ref().unwrap().0); }
    l.push(Loud(10)); l.push(Loud(11)); l.push(Loud(12));
    let mut i = l.into_iter(); i.next(); println!("rest"); drop(i);
    let mut z = Vec2::new();
    for _ in 0..3 { z.push(()); }
    println!("{} {:?} {}", z.len(), z.pop(), z.into_iter().count());
}
