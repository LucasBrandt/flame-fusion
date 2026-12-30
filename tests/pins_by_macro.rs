// What `pin!` makes is a Pin, with a Pin's methods: `get_ref` belongs to a `Pin<&T>`, the others to a `Pin<&mut T>`.
use std::cell::Cell;
use std::future::Future;
use std::marker::PhantomPinned;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

struct Pinned {
    value: Cell<u32>,
    _pin: PhantomPinned,
}
impl Pinned {
    fn get_ref(&self) -> &'static str {
        "my own"
    }
    fn bump(self: Pin<&mut Self>) -> u32 {
        self.value.set(self.value.get() + 1);
        self.into_ref().get_ref().value.get()
    }
}
struct Plain(i32);
struct Loud(&'static str);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
fn look(p: Pin<&Pinned>) -> u32 {
    p.get_ref().value.get()
}
fn poll<F: Future>(f: Pin<&mut F>) -> Option<F::Output> {
    match f.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(x) => Some(x),
        Poll::Pending => None,
    }
}

fn main() {
    let mut p = pin!(Pinned { value: Cell::new(4), _pin: PhantomPinned });
    println!("{} {}", p.as_ref().get_ref().value.get(), p.get_ref());
    println!("{} {}", p.as_mut().bump(), p.as_mut().bump());
    println!("{} {}", look(p.as_ref()), look(p.into_ref()));

    let mut q = pin!(Plain(1));
    q.as_mut().get_mut().0 += 1;
    q.0 += 1;
    q.set(Plain(q.0 * 10));
    println!("{} {}", q.0, q.as_ref().get_ref().0);
    let inner: &mut Plain = q.get_mut();
    inner.0 = 7;
    println!("{}", inner.0);

    let mut n = pin!(5);
    *n += 1;
    *n.as_mut() += 1;
    println!("{n} {:?} {}", n, n.as_ref().get_ref());

    let held = pin!(Loud("held"));
    println!("{}", held.0);
    let mut f = pin!(async {
        let _l = Loud("in the future");
        std::future::ready(3).await
    });
    println!("{:?}", poll(f.as_mut()));
    println!("{}", pin!(Loud("at once")).as_ref().get_ref().0);
    println!("end");
}
