// Written by hand, as such things are in the wild.
#![allow(dangerous_implicit_autorefs)]
// Custom DSTs built from slices, wakers by hand, small strings in a union, a lock-free stack, slices of bytes as headers.
use std::{
    alloc::{self, Layout},
    cell::RefCell,
    fmt,
    future::Future,
    marker::PhantomPinned,
    mem::{self, ManuallyDrop, MaybeUninit},
    pin::Pin,
    ptr,
    sync::{
        atomic::{AtomicPtr, AtomicUsize, Ordering::*},
        Arc,
    },
    task::{Context, Poll, RawWaker, RawWakerVTable, Waker},
};
#[repr(C)]
struct Packet {
    kind: u8,
    seq: u32,
    body: [u8],
}
impl Packet {
    fn new(kind: u8, seq: u32, body: &[u8]) -> Box<Packet> {
        unsafe {
            let l = Layout::from_size_align(mem::offset_of!(Head, end) + body.len(), 4)
                .unwrap()
                .pad_to_align();
            let p = alloc::alloc(l);
            let q = ptr::slice_from_raw_parts_mut(p, body.len()) as *mut Packet;
            (&raw mut (*q).kind).write(kind);
            (&raw mut (*q).seq).write(seq);
            ptr::copy_nonoverlapping(body.as_ptr(), (&raw mut (*q).body).cast::<u8>(), body.len());
            Box::from_raw(q)
        }
    }
    fn sum(&self) -> u32 {
        self.body.iter().map(|b| *b as u32).sum::<u32>() + self.seq
    }
}
#[repr(C)]
struct Head {
    kind: u8,
    seq: u32,
    end: [u8; 0],
}
#[repr(transparent)]
struct Lower(str);
impl Lower {
    fn new(s: &str) -> Option<&Lower> {
        s.chars()
            .all(|c| c.is_lowercase())
            .then(|| unsafe { &*(s as *const str as *const Lower) })
    }
    fn first(&self) -> Option<char> {
        self.0.chars().next()
    }
    fn boxed(s: String) -> Box<Lower> {
        unsafe { Box::from_raw(Box::into_raw(s.into_boxed_str()) as *mut Lower) }
    }
}
impl fmt::Debug for Lower {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "l{:?}", &self.0)
    }
}
#[repr(C)]
union Small {
    heap: ManuallyDrop<Box<str>>,
    near: Near,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Near {
    buf: [u8; 15],
    len: u8,
}
struct Str {
    u: Small,
    is_heap: bool,
}
impl Str {
    fn new(s: &str) -> Self {
        if s.len() <= 15 {
            let mut buf = [0; 15];
            buf[..s.len()].copy_from_slice(s.as_bytes());
            Str {
                u: Small {
                    near: Near { buf, len: s.len() as u8 },
                },
                is_heap: false,
            }
        } else {
            Str {
                u: Small {
                    heap: ManuallyDrop::new(s.into()),
                },
                is_heap: true,
            }
        }
    }
    fn get(&self) -> &str {
        unsafe {
            if self.is_heap {
                &self.u.heap
            } else {
                std::str::from_utf8_unchecked(&self.u.near.buf[..self.u.near.len as usize])
            }
        }
    }
    fn push(&mut self, c: char) {
        let mut s = self.get().to_string();
        s.push(c);
        *self = Str::new(&s);
    }
}
impl Drop for Str {
    fn drop(&mut self) {
        if self.is_heap {
            print!("~heap ");
            unsafe { ManuallyDrop::drop(&mut self.u.heap) }
        }
    }
}
struct Stack<T> {
    head: AtomicPtr<Node<T>>,
    n: AtomicUsize,
}
struct Node<T> {
    v: ManuallyDrop<T>,
    next: *mut Node<T>,
}
unsafe impl<T: Send> Send for Stack<T> {}
unsafe impl<T: Send> Sync for Stack<T> {}
impl<T> Stack<T> {
    const fn new() -> Self {
        Stack {
            head: AtomicPtr::new(ptr::null_mut()),
            n: AtomicUsize::new(0),
        }
    }
    fn push(&self, v: T) {
        let n = Box::into_raw(Box::new(Node {
            v: ManuallyDrop::new(v),
            next: ptr::null_mut(),
        }));
        let mut h = self.head.load(Relaxed);
        loop {
            unsafe {
                (*n).next = h;
            }
            match self.head.compare_exchange_weak(h, n, Release, Relaxed) {
                Ok(_) => break,
                Err(x) => h = x,
            }
        }
        self.n.fetch_add(1, Relaxed);
    }
    fn take(&self) -> Vec<T> {
        let mut n = self.head.swap(ptr::null_mut(), Acquire);
        let mut out = vec![];
        while !n.is_null() {
            let b = unsafe { Box::from_raw(n) };
            n = b.next;
            out.push(ManuallyDrop::into_inner(b.v));
        }
        out
    }
}
impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        self.take();
    }
}
static VT: RawWakerVTable = RawWakerVTable::new(
    |p| unsafe {
        Arc::increment_strong_count(p as *const AtomicUsize);
        RawWaker::new(p, &VT)
    },
    |p| unsafe {
        let a = Arc::from_raw(p as *const AtomicUsize);
        a.fetch_add(1, SeqCst);
    },
    |p| unsafe {
        (*(p as *const AtomicUsize)).fetch_add(100, SeqCst);
    },
    |p| unsafe { drop(Arc::from_raw(p as *const AtomicUsize)) },
);
fn waker(a: &Arc<AtomicUsize>) -> Waker {
    unsafe { Waker::from_raw(RawWaker::new(Arc::into_raw(a.clone()).cast(), &VT)) }
}
struct SelfRef {
    text: String,
    at: *const u8,
    len: usize,
    _p: PhantomPinned,
}
impl SelfRef {
    fn new(s: &str) -> Pin<Box<Self>> {
        let mut b = Box::pin(SelfRef {
            text: s.into(),
            at: ptr::null(),
            len: 0,
            _p: PhantomPinned,
        });
        let w = b.text.find(' ').unwrap_or(s.len());
        let p = b.text.as_ptr();
        unsafe {
            let m = b.as_mut().get_unchecked_mut();
            m.at = p;
            m.len = w;
        }
        b
    }
    fn word(self: Pin<&Self>) -> &str {
        unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(self.at, self.len)) }
    }
    fn next(self: Pin<&mut Self>) -> bool {
        unsafe {
            let m = self.get_unchecked_mut();
            let from = m.at.offset_from(m.text.as_ptr()) as usize + m.len;
            if from >= m.text.len() {
                return false;
            }
            let rest = &m.text[from + 1..];
            m.at = rest.as_ptr();
            m.len = rest.find(' ').unwrap_or(rest.len());
            true
        }
    }
}
struct Twice<F> {
    inner: F,
    polls: u32,
}
impl<F: Future> Future for Twice<F> {
    type Output = (F::Output, u32);
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let (f, n) = unsafe {
            let m = self.get_unchecked_mut();
            (Pin::new_unchecked(&mut m.inner), &mut m.polls)
        };
        *n += 1;
        if *n == 1 {
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        f.poll(cx).map(|x| (x, *n))
    }
}
fn main() {
    let p = Packet::new(7, 1000, b"hello");
    println!("{} {} {:?} {} {}", p.kind, p.seq, &p.body, p.sum(), mem::size_of_val(&*p));
    let mut q = Packet::new(1, 2, &[]);
    q.seq += 5;
    println!("{} {}", q.sum(), mem::size_of_val(&*q));
    let l = [p, q];
    println!("{:?}", l.iter().map(|p| p.body.len()).collect::<Vec<_>>());
    println!(
        "{:?} {:?} {:?}",
        Lower::new("abc"),
        Lower::new("aBc").is_none(),
        Lower::new("xyz").and_then(Lower::first)
    );
    let b = Lower::boxed("boxed".into());
    println!("{:?} {}", b, b.0.len());
    let mut s = [Str::new("tiny"), Str::new("exactly15 bytes"), Str::new("a somewhat longer text")];
    println!(
        "{:?} {}",
        s.iter().map(|s| (s.get().len(), s.is_heap)).collect::<Vec<_>>(),
        mem::size_of::<Small>()
    );
    s[1].push('!');
    s[0].push('é');
    s[2].push('.');
    println!();
    println!("{}", s.iter().map(Str::get).collect::<Vec<_>>().join("|"));
    drop(s);
    println!();
    let st = Arc::new(Stack::new());
    let hs: Vec<_> = (0..4)
        .map(|t| {
            let st = st.clone();
            std::thread::spawn(move || {
                for i in 0..25 {
                    st.push(t * 100 + i)
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let mut all = st.take();
    all.sort();
    println!("{} {} {:?}", all.len(), st.n.load(SeqCst), &all[48..52]);
    st.push(1);
    st.push(2);
    println!("{:?}", st.take());
    let a = Arc::new(AtomicUsize::new(0));
    let w = waker(&a);
    let w2 = w.clone();
    println!("{} {}", Arc::strong_count(&a), w.will_wake(&w2));
    w2.wake();
    w.wake_by_ref();
    println!("{} {}", Arc::strong_count(&a), a.load(SeqCst));
    let mut cx = Context::from_waker(&w);
    let mut f = Box::pin(Twice {
        inner: async {
            let x = RefCell::new(5);
            *x.borrow_mut() += 1;
            std::future::ready(x.into_inner()).await
        },
        polls: 0,
    });
    println!("{:?} {:?} {}", f.as_mut().poll(&mut cx), f.as_mut().poll(&mut cx), a.load(SeqCst));
    drop(w);
    println!("{}", Arc::strong_count(&a));
    let mut r = SelfRef::new("one two three");
    let mut out = vec![r.as_ref().word().to_string()];
    while r.as_mut().next() {
        out.push(r.as_ref().word().to_string());
    }
    println!("{:?}", out);
    let bytes: Vec<u8> = [&5u16.to_le_bytes()[..], &[1, 2], &70000u32.to_le_bytes()].concat();
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct H {
        a: u16,
        b: [u8; 2],
        c: u32,
    }
    let h = unsafe { bytes.as_ptr().cast::<H>().read_unaligned() };
    println!("{:?} {}", h, bytes.len() == mem::size_of::<H>());
    let raw = unsafe { std::slice::from_raw_parts((&raw const h).cast::<MaybeUninit<u8>>(), 8) };
    println!("{:?}", raw.iter().map(|b| unsafe { b.assume_init() }).collect::<Vec<_>>() == bytes);
}
