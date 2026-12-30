// Written by hand, as such things are in the wild.
#![allow(dangerous_implicit_autorefs)]
// The Vec of the Nomicon with its iterators and a Drain, own Rc/Weak, RefCell and Once.
use std::{
    alloc::{self, Layout},
    cell::{Cell, UnsafeCell},
    fmt::Debug,
    marker::PhantomData,
    mem,
    ops::{Deref, DerefMut},
    ptr::{self, NonNull},
};
struct RawBuf<T> {
    p: NonNull<T>,
    cap: usize,
}
impl<T> RawBuf<T> {
    fn new() -> Self {
        RawBuf {
            p: NonNull::dangling(),
            cap: if mem::size_of::<T>() == 0 { usize::MAX } else { 0 },
        }
    }
    fn grow(&mut self) {
        assert!(mem::size_of::<T>() != 0, "capacity overflow");
        let (cap, l) = if self.cap == 0 {
            (1, Layout::array::<T>(1).unwrap())
        } else {
            (2 * self.cap, Layout::array::<T>(2 * self.cap).unwrap())
        };
        let p = if self.cap == 0 {
            unsafe { alloc::alloc(l) }
        } else {
            unsafe { alloc::realloc(self.p.as_ptr() as *mut u8, Layout::array::<T>(self.cap).unwrap(), l.size()) }
        };
        self.p = NonNull::new(p as *mut T).unwrap();
        self.cap = cap;
    }
}
impl<T> Drop for RawBuf<T> {
    fn drop(&mut self) {
        if self.cap != 0 && mem::size_of::<T>() != 0 {
            unsafe { alloc::dealloc(self.p.as_ptr() as *mut u8, Layout::array::<T>(self.cap).unwrap()) }
        }
    }
}
struct MyVec<T> {
    buf: RawBuf<T>,
    len: usize,
}
impl<T> MyVec<T> {
    fn new() -> Self {
        MyVec {
            buf: RawBuf::new(),
            len: 0,
        }
    }
    fn ptr(&self) -> *mut T {
        self.buf.p.as_ptr()
    }
    fn push(&mut self, x: T) {
        if self.len == self.buf.cap {
            self.buf.grow()
        }
        unsafe { ptr::write(self.ptr().add(self.len), x) }
        self.len += 1;
    }
    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            None
        } else {
            self.len -= 1;
            unsafe { Some(ptr::read(self.ptr().add(self.len))) }
        }
    }
    fn insert(&mut self, i: usize, x: T) {
        assert!(i <= self.len, "index out of bounds");
        if self.len == self.buf.cap {
            self.buf.grow()
        }
        unsafe {
            ptr::copy(self.ptr().add(i), self.ptr().add(i + 1), self.len - i);
            ptr::write(self.ptr().add(i), x)
        }
        self.len += 1;
    }
    fn remove(&mut self, i: usize) -> T {
        assert!(i < self.len, "index out of bounds");
        unsafe {
            self.len -= 1;
            let r = ptr::read(self.ptr().add(i));
            ptr::copy(self.ptr().add(i + 1), self.ptr().add(i), self.len - i);
            r
        }
    }
    fn into_iter(self) -> IntoIter<T> {
        let iter = unsafe { RawIter::new(&self) };
        let buf = unsafe { ptr::read(&self.buf) };
        mem::forget(self);
        IntoIter { iter, _buf: buf }
    }
    fn drain(&mut self) -> Drain<'_, T> {
        let iter = unsafe { RawIter::new(&self) };
        self.len = 0;
        Drain { iter, _v: PhantomData }
    }
}
impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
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
struct RawIter<T> {
    start: *const T,
    end: *const T,
}
impl<T> RawIter<T> {
    unsafe fn new(s: &[T]) -> Self {
        RawIter {
            start: s.as_ptr(),
            end: if mem::size_of::<T>() == 0 {
                (s.as_ptr() as usize + s.len()) as *const _
            } else if s.is_empty() {
                s.as_ptr()
            } else {
                unsafe { s.as_ptr().add(s.len()) }
            },
        }
    }
}
impl<T> Iterator for RawIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.start == self.end {
            None
        } else {
            unsafe {
                if mem::size_of::<T>() == 0 {
                    self.start = (self.start as usize + 1) as *const _;
                    Some(ptr::read(NonNull::<T>::dangling().as_ptr()))
                } else {
                    let old = self.start;
                    self.start = self.start.offset(1);
                    Some(ptr::read(old))
                }
            }
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let z = mem::size_of::<T>();
        let n = (self.end as usize - self.start as usize) / if z == 0 { 1 } else { z };
        (n, Some(n))
    }
}
impl<T> DoubleEndedIterator for RawIter<T> {
    fn next_back(&mut self) -> Option<T> {
        if self.start == self.end {
            None
        } else {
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
struct IntoIter<T> {
    _buf: RawBuf<T>,
    iter: RawIter<T>,
}
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.iter.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}
impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        self.iter.next_back()
    }
}
impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        for _ in &mut *self {}
    }
}
struct Drain<'a, T: 'a> {
    _v: PhantomData<&'a mut MyVec<T>>,
    iter: RawIter<T>,
}
impl<'a, T> Iterator for Drain<'a, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.iter.next()
    }
}
impl<'a, T> Drop for Drain<'a, T> {
    fn drop(&mut self) {
        for _ in &mut *self {}
    }
}
#[derive(Debug)]
struct D(i32);
impl Drop for D {
    fn drop(&mut self) {
        print!("~{} ", self.0)
    }
}
#[derive(Debug, Clone, Copy)]
struct Zst;
struct Inner<T> {
    strong: Cell<usize>,
    weak: Cell<usize>,
    val: mem::ManuallyDrop<T>,
}
struct MyRc<T>(NonNull<Inner<T>>, PhantomData<Inner<T>>);
struct MyWeak<T>(NonNull<Inner<T>>);
impl<T> MyRc<T> {
    fn new(v: T) -> Self {
        MyRc(
            NonNull::from(Box::leak(Box::new(Inner {
                strong: Cell::new(1),
                weak: Cell::new(1),
                val: mem::ManuallyDrop::new(v),
            }))),
            PhantomData,
        )
    }
    fn cyclic(f: impl FnOnce(&MyWeak<T>) -> T) -> Self {
        unsafe {
            let l = Layout::new::<Inner<T>>();
            let p = alloc::alloc(l).cast::<Inner<T>>();
            (&raw mut (*p).strong).write(Cell::new(0));
            (&raw mut (*p).weak).write(Cell::new(1));
            let w = MyWeak(NonNull::new(p).unwrap());
            let v = f(&w);
            (&raw mut (*p).val).write(mem::ManuallyDrop::new(v));
            (*p).strong.set(1);
            mem::forget(w);
            MyRc(NonNull::new(p).unwrap(), PhantomData)
        }
    }
    fn i(&self) -> &Inner<T> {
        unsafe { self.0.as_ref() }
    }
    fn weak(&self) -> MyWeak<T> {
        self.i().weak.set(self.i().weak.get() + 1);
        MyWeak(self.0)
    }
    fn get_mut(&mut self) -> Option<&mut T> {
        if self.i().strong.get() == 1 && self.i().weak.get() == 1 {
            Some(unsafe { &mut (*self.0.as_ptr()).val })
        } else {
            None
        }
    }
}
impl<T> Clone for MyRc<T> {
    fn clone(&self) -> Self {
        self.i().strong.set(self.i().strong.get() + 1);
        MyRc(self.0, PhantomData)
    }
}
impl<T> Deref for MyRc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.i().val
    }
}
impl<T> Drop for MyRc<T> {
    fn drop(&mut self) {
        unsafe {
            let i = self.0.as_ptr();
            (*i).strong.set((*i).strong.get() - 1);
            if (*i).strong.get() == 0 {
                mem::ManuallyDrop::drop(&mut (*i).val);
                drop(MyWeak(self.0));
            }
        }
    }
}
impl<T> MyWeak<T> {
    fn up(&self) -> Option<MyRc<T>> {
        unsafe {
            let i = self.0.as_ptr();
            if (*i).strong.get() == 0 {
                None
            } else {
                (*i).strong.set((*i).strong.get() + 1);
                Some(MyRc(self.0, PhantomData))
            }
        }
    }
}
impl<T> Clone for MyWeak<T> {
    fn clone(&self) -> Self {
        unsafe {
            let i = self.0.as_ptr();
            (*i).weak.set((*i).weak.get() + 1);
        }
        MyWeak(self.0)
    }
}
impl<T> Drop for MyWeak<T> {
    fn drop(&mut self) {
        unsafe {
            let i = self.0.as_ptr();
            (*i).weak.set((*i).weak.get() - 1);
            if (*i).weak.get() == 0 {
                print!("[freed] ");
                alloc::dealloc(self.0.as_ptr().cast(), Layout::new::<Inner<T>>());
            }
        }
    }
}
struct Node {
    name: &'static str,
    me: MyWeak<Node>,
    kids: MyCell<Vec<MyRc<Node>>>,
}
impl Drop for Node {
    fn drop(&mut self) {
        print!("~{} {} ", self.name, self.me.up().is_none());
    }
}
struct MyCell<T> {
    state: Cell<isize>,
    v: UnsafeCell<T>,
}
struct Ref<'a, T>(&'a T, &'a Cell<isize>);
struct RefMut<'a, T>(&'a mut T, &'a Cell<isize>);
impl<T> MyCell<T> {
    const fn new(v: T) -> Self {
        MyCell {
            state: Cell::new(0),
            v: UnsafeCell::new(v),
        }
    }
    fn read(&self) -> Option<Ref<'_, T>> {
        (self.state.get() >= 0).then(|| {
            self.state.set(self.state.get() + 1);
            Ref(unsafe { &*self.v.get() }, &self.state)
        })
    }
    fn write(&self) -> Option<RefMut<'_, T>> {
        (self.state.get() == 0).then(|| {
            self.state.set(-1);
            RefMut(unsafe { &mut *self.v.get() }, &self.state)
        })
    }
}
impl<T> Drop for Ref<'_, T> {
    fn drop(&mut self) {
        self.1.set(self.1.get() - 1)
    }
}
impl<T> Drop for RefMut<'_, T> {
    fn drop(&mut self) {
        self.1.set(0)
    }
}
impl<T> Deref for Ref<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0
    }
}
impl<T> Deref for RefMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0
    }
}
impl<T> DerefMut for RefMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0
    }
}
fn show<T: Debug>(v: &MyVec<T>) {
    println!("{:?} {} {}", &**v, v.len, v.buf.cap);
}
fn main() {
    let mut v = MyVec::new();
    for i in 0..5 {
        v.push(D(i));
    }
    show(&v);
    v.insert(2, D(20));
    println!("{:?}", v.remove(0));
    show(&v);
    v.swap(0, 3);
    v.sort_by_key(|d| -d.0);
    show(&v);
    println!("{:?}", v.pop());
    {
        let mut d = v.drain();
        println!("{:?} {:?}", d.next(), d.iter.size_hint());
    }
    println!();
    show(&v);
    for i in 7..11 {
        v.push(D(i));
    }
    let mut it = v.into_iter();
    println!("{:?} {:?} {:?}", it.next(), it.next_back(), it.size_hint());
    drop(it);
    println!();
    let mut z = MyVec::new();
    for _ in 0..3 {
        z.push(Zst);
    }
    show(&z);
    println!("{:?}", z.pop());
    let mut i = z.into_iter();
    println!("{:?} {:?} {:?}", i.size_hint(), i.next_back(), i.next());
    println!("{:?}", i.next());
    let mut s = MyVec::new();
    s.push("a".to_string());
    s.push("b".into());
    s[0].push('!');
    s.first_mut().unwrap().push('?');
    show(&s);
    println!("{}", s.into_iter().rev().collect::<Vec<_>>().join("-"));
    let r = std::panic::catch_unwind(|| {
        let mut v = MyVec::new();
        v.push(D(1));
        v.insert(3, D(2));
    });
    println!("{}", r.is_err());
    let mut a = MyRc::new(D(50));
    a.get_mut().unwrap().0 += 1;
    let w = a.weak();
    let b = a.clone();
    println!("{:?} {} {}", a.0 == b.0, a.i().strong.get(), a.get_mut().is_none());
    drop(a);
    println!("{:?}", w.up().map(|r| r.0.as_ptr().is_null()));
    drop(b);
    println!("{}", w.up().is_none());
    drop(w);
    println!();
    let n = MyRc::cyclic(|me| Node {
        name: "root",
        me: me.clone(),
        kids: MyCell::new(vec![]),
    });
    n.kids.write().unwrap().push(MyRc::cyclic(|me| Node {
        name: "kid",
        me: me.clone(),
        kids: MyCell::new(vec![]),
    }));
    {
        let r = n.kids.read().unwrap();
        println!("{} {} {}", r[0].name, n.kids.write().is_none(), n.kids.read().is_some());
    }
    println!("{}", ptr::eq(&*n.me.up().unwrap(), &*n));
    drop(n);
    println!();
}
