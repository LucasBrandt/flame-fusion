// Written by hand, as such things are in the wild.
// Intrusive lists with container_of, a B-tree-ish node with header casts, tagged pointers, a copy-on-write string.
#![allow(dangerous_implicit_autorefs)]
use std::{
    cell::Cell,
    fmt,
    mem::{self, offset_of, MaybeUninit},
    ops::Deref,
    ptr::{self, NonNull},
    sync::atomic::{fence, AtomicUsize, Ordering},
};
#[repr(C)]
struct Link {
    next: Cell<*const Link>,
    prev: Cell<*const Link>,
}
impl Link {
    const fn new() -> Self {
        Link {
            next: Cell::new(ptr::null()),
            prev: Cell::new(ptr::null()),
        }
    }
    fn init(&self) {
        self.next.set(self);
        self.prev.set(self);
    }
    // (By pointer: whoever goes from the link to all of the task needs one to all of it.)
    unsafe fn add(&self, n: *const Link) {
        unsafe {
            (*n).prev.set(self);
            (*n).next.set(self.next.get());
            (*self.next.get()).prev.set(n);
            self.next.set(n);
        }
    }
    unsafe fn del(&self) {
        unsafe {
            (*self.prev.get()).next.set(self.next.get());
            (*self.next.get()).prev.set(self.prev.get());
        }
        self.init();
    }
    fn is_empty(&self) -> bool {
        ptr::eq(self.next.get(), self)
    }
}
struct Task {
    id: u32,
    by_age: Link,
    name: String,
    by_prio: Link,
    prio: u8,
}
macro_rules! container {
    ($p:expr, $t:ty, $f:ident) => {
        unsafe { &*$p.byte_sub(offset_of!($t, $f)).cast::<$t>() }
    };
}
fn walk<'a>(head: &'a Link, f: impl Fn(*const Link) -> &'a Task) -> Vec<(u32, &'a str)> {
    let mut out = vec![];
    let mut n = head.next.get();
    while !ptr::eq(n, head) {
        let t = f(n);
        out.push((t.id, t.name.as_str()));
        n = unsafe { (*n).next.get() };
    }
    out
}
#[repr(C)]
struct Header {
    len: u16,
    height: u8,
}
#[repr(C)]
struct Leaf {
    h: Header,
    keys: [MaybeUninit<u32>; 4],
    vals: [MaybeUninit<String>; 4],
}
#[repr(C)]
struct Inner {
    leaf: Leaf,
    kids: [MaybeUninit<*mut Leaf>; 5],
}
unsafe fn leaf(items: &[(u32, &str)]) -> *mut Leaf {
    unsafe {
        let mut l = Box::<Leaf>::new_uninit();
        let p = l.as_mut_ptr();
        (&raw mut (*p).h).write(Header {
            len: items.len() as u16,
            height: 0,
        });
        for (i, (k, v)) in items.iter().enumerate() {
            (*p).keys[i].write(*k);
            (*p).vals[i].write(v.to_string());
        }
        Box::into_raw(l.assume_init())
    }
}
unsafe fn inner(items: &[(u32, &str)], kids: &[*mut Leaf]) -> *mut Leaf {
    unsafe {
        let mut l = Box::<Inner>::new_uninit();
        let p = l.as_mut_ptr();
        let q = &raw mut (*p).leaf;
        (&raw mut (*q).h).write(Header {
            len: items.len() as u16,
            height: (*kids[0]).h.height + 1,
        });
        for (i, (k, v)) in items.iter().enumerate() {
            (*q).keys[i].write(*k);
            (*q).vals[i].write(v.to_string());
        }
        for (i, k) in kids.iter().enumerate() {
            (*p).kids[i].write(*k);
        }
        Box::into_raw(l.assume_init()).cast()
    }
}
unsafe fn visit(n: *const Leaf, f: &mut dyn FnMut(u32, &str)) {
    unsafe {
        let len = (*n).h.len as usize;
        for i in 0..=len {
            if (*n).h.height > 0 {
                visit((*n.cast::<Inner>()).kids[i].assume_init(), f);
            }
            if i < len {
                f((*n).keys[i].assume_init(), (*n).vals[i].assume_init_ref());
            }
        }
    }
}
unsafe fn free(n: *mut Leaf) {
    unsafe {
        let len = (*n).h.len as usize;
        for v in &mut (*n).vals[..len] {
            v.assume_init_drop();
        }
        if (*n).h.height > 0 {
            for i in 0..=len {
                free((*n.cast::<Inner>()).kids[i].assume_init());
            }
            drop(Box::from_raw(n.cast::<Inner>()));
        } else {
            drop(Box::from_raw(n));
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Tagged<T>(*const T);
impl<T> Tagged<T> {
    fn new(p: *const T, tag: usize) -> Self {
        assert!(tag < mem::align_of::<T>() && p.addr() & (mem::align_of::<T>() - 1) == 0);
        Tagged(p.map_addr(|a| a | tag))
    }
    fn tag(self) -> usize {
        self.0.addr() & (mem::align_of::<T>() - 1)
    }
    fn ptr(self) -> *const T {
        self.0.map_addr(|a| a & !(mem::align_of::<T>() - 1))
    }
}
#[repr(C)]
struct Shared {
    count: AtomicUsize,
    len: usize,
    data: [u8; 0],
}
struct Text(NonNull<Shared>);
impl Text {
    fn layout(n: usize) -> std::alloc::Layout {
        std::alloc::Layout::from_size_align(offset_of!(Shared, data) + n, mem::align_of::<Shared>())
            .unwrap()
            .pad_to_align()
    }
    fn new(s: &str) -> Self {
        unsafe {
            let p = std::alloc::alloc(Self::layout(s.len())).cast::<Shared>();
            (&raw mut (*p).count).write(AtomicUsize::new(1));
            (&raw mut (*p).len).write(s.len());
            ptr::copy_nonoverlapping(s.as_ptr(), (&raw mut (*p).data).cast(), s.len());
            Text(NonNull::new_unchecked(p))
        }
    }
    fn count(&self) -> usize {
        unsafe { self.0.as_ref().count.load(Ordering::Relaxed) }
    }
    fn shout(&mut self) {
        if self.count() > 1 {
            *self = Text::new(self);
        }
        unsafe {
            let p = self.0.as_ptr();
            let n = (*p).len;
            std::slice::from_raw_parts_mut((&raw mut (*p).data).cast::<u8>(), n).make_ascii_uppercase();
        }
    }
}
impl Clone for Text {
    fn clone(&self) -> Self {
        unsafe { self.0.as_ref() }.count.fetch_add(1, Ordering::Relaxed);
        Text(self.0)
    }
}
impl Drop for Text {
    fn drop(&mut self) {
        unsafe {
            if self.0.as_ref().count.fetch_sub(1, Ordering::Release) != 1 {
                return;
            }
            fence(Ordering::Acquire);
            let n = self.0.as_ref().len;
            println!("free {n}");
            std::alloc::dealloc(self.0.as_ptr().cast(), Self::layout(n));
        }
    }
}
impl Deref for Text {
    type Target = str;
    fn deref(&self) -> &str {
        unsafe {
            let p = self.0.as_ptr();
            std::str::from_utf8_unchecked(std::slice::from_raw_parts((&raw const (*p).data).cast(), (*p).len))
        }
    }
}
impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}x{}", &**self, self.count())
    }
}
fn main() {
    let (age, prio) = (Link::new(), Link::new());
    age.init();
    prio.init();
    let tasks: Vec<Box<Task>> = ["init", "shell", "cron", "idle"]
        .iter()
        .enumerate()
        .map(|(i, n)| {
            Box::new(Task {
                id: i as u32,
                by_age: Link::new(),
                name: n.to_string(),
                by_prio: Link::new(),
                prio: [3, 9, 1, 5][i],
            })
        })
        .collect();
    unsafe {
        for t in &tasks {
            age.add(&raw const (*(&raw const **t)).by_age);
            let mut at: *const Link = &prio;
            while !ptr::eq((*at).next.get(), &prio) && container!((*at).next.get(), Task, by_prio).prio > t.prio {
                at = (*at).next.get();
            }
            (*at).add(&raw const (*(&raw const **t)).by_prio);
        }
    }
    println!("{:?}", walk(&age, |p| container!(p, Task, by_age)));
    println!("{:?}", walk(&prio, |p| container!(p, Task, by_prio)));
    unsafe {
        tasks[1].by_prio.del();
        tasks[0].by_age.del();
    }
    println!(
        "{:?} {:?} {}",
        walk(&age, |p| container!(p, Task, by_age)),
        walk(&prio, |p| container!(p, Task, by_prio)),
        tasks[1].by_prio.is_empty()
    );
    unsafe {
        for t in &tasks {
            t.by_age.del();
        }
    }
    println!("{}", age.is_empty());
    unsafe {
        let l = leaf(&[(1, "a"), (2, "b")]);
        let r = leaf(&[(5, "e")]);
        let m = inner(&[(9, "i")], &[leaf(&[(8, "h")]), leaf(&[])]);
        println!("{} {}", (*m).h.height, (*l).h.len);
        (*r).vals[0].assume_init_mut().push('!');
        let root = inner(&[(3, "c")], &[l, r]);
        let mut out = vec![];
        visit(root, &mut |k, v| out.push(format!("{k}{v}")));
        visit(m, &mut |k, v| out.push(format!("{k}{v}")));
        println!("{}", out.join(" "));
        free(root);
        free(m);
    }
    let xs = [10u64, 20, 30];
    let ts: Vec<Tagged<u64>> = xs.iter().enumerate().map(|(i, x)| Tagged::new(x, i * 2)).collect();
    println!("{:?}", ts.iter().map(|t| (t.tag(), unsafe { *t.ptr() })).collect::<Vec<_>>());
    println!("{} {}", ts[0] == Tagged::new(&xs[0], 0), ts[1].ptr() == &raw const xs[1]);
    let a = Text::new("shared text");
    let mut b = a.clone();
    println!("{a:?} {b:?} {}", a.as_ptr() == b.as_ptr());
    b.shout();
    println!("{a:?} {b:?} {}", a.as_ptr() == b.as_ptr());
    b.shout();
    let c = [a.clone(), b.clone(), Text::new("")];
    drop(a);
    println!("{c:?} {}", b.find("TEXT").unwrap());
}
