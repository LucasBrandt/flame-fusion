use std::pin::Pin; use std::future::Future; use std::task::*;
fn go(b: Box<dyn Future<Output = i32>>) -> Pin<Box<dyn Future<Output = i32>>> { Pin::from(b) }
fn main() { let mut f = go(Box::new(async { 4 })); println!("{:?}", f.as_mut().poll(&mut Context::from_waker(Waker::noop()))); let p = Pin::from(Box::new(5)); println!("{} {:?}", *p + 1, p); let mut v: Pin<Box<Vec<i32>>> = Box::new(vec![1]).into(); v.push(2); println!("{v:?}"); }
