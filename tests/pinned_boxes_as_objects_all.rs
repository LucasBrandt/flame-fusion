use std::any::Any;
use std::fmt::{Debug, Display};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
trait Show {
    fn show(&self) -> String;
    fn add(&mut self) {}
}
impl Show for i32 {
    fn show(&self) -> String {
        format!("i32 {self}")
    }
    fn add(&mut self) {
        *self += 1;
    }
}
impl<P: std::ops::Deref<Target = i32>> Show for Pin<P> {
    fn show(&self) -> String {
        format!("pin {}", **self)
    }
}
trait Of {
    fn of(self) -> i32;
}
impl Of for Pin<Box<i32>> {
    fn of(self) -> i32 {
        *self * 2
    }
}
struct F(i32);
impl Future for F {
    type Output = i32;
    fn poll(self: Pin<&mut Self>, _: &mut Context) -> Poll<i32> {
        Poll::Ready(self.0)
    }
}
fn main() {
    let a: Pin<Box<i32>> = Box::pin(1);
    let b: Pin<Box<dyn Show>> = Box::pin(2);
    println!("{} {}", a.show(), b.show());
    let c: Pin<Box<dyn Display>> = a;
    println!("{c}");
    let d: Pin<Box<dyn Debug + Send>> = Box::pin(4);
    println!("{d:?}");
    let e: Box<dyn Show> = Box::new(Box::pin(5));
    println!("{}", e.show());
    println!("{}", Box::pin(6).of());
    let f: Pin<Box<dyn Any>> = Box::pin(7);
    println!("{:?}", f.downcast_ref::<i32>());
    let mut g: Pin<Box<dyn Show>> = Box::pin(8);
    unsafe { g.as_mut().get_unchecked_mut().add() };
    println!("{}", g.show());
    let mut p: Pin<Box<i32>> = Box::pin(10);
    p.set(11);
    *p += 1;
    let q: Pin<Box<dyn Show>> = p;
    println!("{}", q.as_ref().show());
    println!("{}", (&*q).show());
    let v: Vec<Pin<Box<dyn Show>>> = vec![Box::pin(1), Box::pin(2)];
    println!("{}", v.iter().map(|x| x.show()).collect::<String>());
    let r: &dyn Show = &Box::pin(3);
    println!("{}", r.show());
    let s: Pin<Box<dyn Show>> = Box::into_pin(Box::new(9) as Box<dyn Show>);
    println!("{}", s.show());
    let mut h: Pin<Box<dyn Future<Output = i32>>> = Box::pin(F(12));
    println!(
        "{:?}",
        h.as_mut().poll(&mut Context::from_waker(Waker::noop()))
    );
    let x: Pin<std::rc::Rc<i32>> = std::rc::Rc::pin(5);
    println!("{}", x.show());
    let y: Pin<std::rc::Rc<dyn Show>> = x;
    println!("{}", y.show());
}
