// Arc by hand, as in the Rustonomicon, and a doubly linked deque on raw pointers.
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::{self, NonNull};
use std::sync::atomic::{self, AtomicUsize, Ordering};

pub struct Arc<T> { ptr: NonNull<ArcInner<T>>, phantom: PhantomData<ArcInner<T>> }
pub struct ArcInner<T> { rc: AtomicUsize, data: T }
unsafe impl<T: Sync + Send> Send for Arc<T> {}
unsafe impl<T: Sync + Send> Sync for Arc<T> {}
impl<T> Arc<T> {
    pub fn new(data: T) -> Arc<T> {
        let boxed = Box::new(ArcInner { rc: AtomicUsize::new(1), data });
        Arc { ptr: NonNull::new(Box::into_raw(boxed)).unwrap(), phantom: PhantomData }
    }
    fn count(this: &Self) -> usize { unsafe { this.ptr.as_ref().rc.load(Ordering::SeqCst) } }
    fn get_mut(this: &mut Self) -> Option<&mut T> {
        if Arc::count(this) == 1 { unsafe { Some(&mut (*this.ptr.as_ptr()).data) } } else { None }
    }
}
impl<T> Deref for Arc<T> { type Target = T; fn deref(&self) -> &T { let inner = unsafe { self.ptr.as_ref() }; &inner.data } }
impl<T> Clone for Arc<T> {
    fn clone(&self) -> Arc<T> {
        let inner = unsafe { self.ptr.as_ref() };
        let old_rc = inner.rc.fetch_add(1, Ordering::Relaxed);
        if old_rc >= isize::MAX as usize { std::process::abort(); }
        Self { ptr: self.ptr, phantom: PhantomData }
    }
}
impl<T> Drop for Arc<T> {
    fn drop(&mut self) {
        let inner = unsafe { self.ptr.as_ref() };
        if inner.rc.fetch_sub(1, Ordering::Release) != 1 { return; }
        atomic::fence(Ordering::Acquire);
        unsafe { let _ = Box::from_raw(self.ptr.as_ptr()); }
    }
}

type Link<T> = Option<NonNull<Node<T>>>;
struct Node<T> { front: Link<T>, back: Link<T>, elem: T }
pub struct LinkedList<T> { front: Link<T>, back: Link<T>, len: usize, _boo: PhantomData<T> }
impl<T> LinkedList<T> {
    pub fn new() -> Self { Self { front: None, back: None, len: 0, _boo: PhantomData } }
    pub fn push_front(&mut self, elem: T) {
        unsafe {
            let new = NonNull::new_unchecked(Box::into_raw(Box::new(Node { front: None, back: None, elem })));
            if let Some(old) = self.front { (*old.as_ptr()).front = Some(new); (*new.as_ptr()).back = Some(old); } else { self.back = Some(new); }
            self.front = Some(new);
            self.len += 1;
        }
    }
    pub fn push_back(&mut self, elem: T) {
        unsafe {
            let new = NonNull::new_unchecked(Box::into_raw(Box::new(Node { front: None, back: None, elem })));
            if let Some(old) = self.back { (*old.as_ptr()).back = Some(new); (*new.as_ptr()).front = Some(old); } else { self.front = Some(new); }
            self.back = Some(new);
            self.len += 1;
        }
    }
    pub fn pop_front(&mut self) -> Option<T> {
        unsafe {
            self.front.map(|node| {
                let boxed_node = Box::from_raw(node.as_ptr());
                let result = boxed_node.elem;
                self.front = boxed_node.back;
                if let Some(new) = self.front { (*new.as_ptr()).front = None; } else { self.back = None; }
                self.len -= 1;
                result
            })
        }
    }
    pub fn front(&self) -> Option<&T> { unsafe { self.front.map(|node| &(*node.as_ptr()).elem) } }
    pub fn back_mut(&mut self) -> Option<&mut T> { unsafe { self.back.map(|node| &mut (*node.as_ptr()).elem) } }
    pub fn iter(&self) -> Iter<'_, T> { Iter { front: self.front, back: self.back, len: self.len, _boo: PhantomData } }
    pub fn cursor_reverse(&mut self) {
        let mut cur = self.front;
        while let Some(n) = cur {
            unsafe {
                let node = &mut *n.as_ptr();
                std::mem::swap(&mut node.front, &mut node.back);
                cur = node.front;
            }
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }
}
impl<T> Drop for LinkedList<T> { fn drop(&mut self) { while self.pop_front().is_some() {} } }
pub struct Iter<'a, T> { front: Link<T>, back: Link<T>, len: usize, _boo: PhantomData<&'a T> }
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.len > 0 { self.front.map(|node| unsafe { self.len -= 1; self.front = (*node.as_ptr()).back; &(*node.as_ptr()).elem }) } else { None }
    }
}
impl<'a, T> DoubleEndedIterator for Iter<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.len > 0 { self.back.map(|node| unsafe { self.len -= 1; self.back = (*node.as_ptr()).front; &(*node.as_ptr()).elem }) } else { None }
    }
}
struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Queue { head: *mut QNode, tail: *mut QNode }
struct QNode { v: i32, next: *mut QNode }
impl Queue {
    fn new() -> Self { Queue { head: ptr::null_mut(), tail: ptr::null_mut() } }
    fn push(&mut self, v: i32) {
        let n = Box::into_raw(Box::new(QNode { v, next: ptr::null_mut() }));
        if self.tail.is_null() { self.head = n; } else { unsafe { (*self.tail).next = n; } }
        self.tail = n;
    }
    fn pop(&mut self) -> Option<i32> {
        if self.head.is_null() { return None; }
        let b = unsafe { Box::from_raw(self.head) };
        self.head = b.next;
        if self.head.is_null() { self.tail = ptr::null_mut(); }
        Some(b.v)
    }
    fn peek_mut(&mut self) -> Option<&mut i32> { unsafe { self.head.as_mut().map(|n| &mut n.v) } }
}
fn main() {
    let mut a = Arc::new(5);
    *Arc::get_mut(&mut a).unwrap() += 1;
    let b = a.clone();
    println!("{} {} {}", *a, *b + 1, Arc::count(&a));
    println!("{}", Arc::get_mut(&mut a).is_none());
    drop(b);
    println!("{:?}", Arc::get_mut(&mut a));
    let l = Arc::new(Loud("shared"));
    let m = l.clone();
    println!("{} {}", l.0, ptr::eq(&*l, &*m));
    drop(l);
    println!("one left");
    drop(m);
    let s = Arc::new(String::from("text"));
    let hs: Vec<_> = (0..3).map(|i| { let s = s.clone(); std::thread::spawn(move || s.len() + i) }).collect();
    println!("{:?} {}", hs.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>(), Arc::count(&s));

    let mut list = LinkedList::new();
    for i in 0..4 { list.push_back(i * 10); }
    list.push_front(-1);
    *list.back_mut().unwrap() += 5;
    println!("{:?} {:?} {}", list.iter().collect::<Vec<_>>(), list.front(), list.len);
    println!("{:?}", list.iter().rev().map(|x| x + 1).collect::<Vec<_>>());
    list.cursor_reverse();
    println!("{:?}", list.iter().collect::<Vec<_>>());
    println!("{:?}", list.pop_front());
    let mut names = LinkedList::new();
    for n in ["x", "y", "z"] { names.push_back(Loud(n)); }
    drop(names.pop_front());
    println!("list goes");
    drop(names);
    let mut q = Queue::new();
    q.push(1); q.push(2); q.push(3);
    if let Some(v) = q.peek_mut() { *v *= 100; }
    println!("{:?} {:?} {}", q.pop(), q.pop(), q.head == q.tail);
    println!("{:?} {:?}", q.pop(), q.pop());
}
