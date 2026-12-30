use std::fmt::Debug;
use std::marker::PhantomData;
fn call(f: &dyn Fn::(i32) -> i32) -> i32 { f(2) }
fn gen<F: Fn::(i32) -> i32>(f: F) -> i32 { f(3) }
fn whr<F>(f: F) -> i32 where F: ::std::ops::Fn::(i32) -> i32 { f(4) }
fn opaque() -> impl Fn::() -> i32 { || 7 }
fn main() {
    let p: PhantomData<dyn Fn::() + ::std::marker::Sync> = PhantomData;
    let q: PhantomData<dyn Fn() + Sync> = p;
    let _ = q;
    println!("{} {} {} {}", call(&|x| x + 1), gen(|x| x * 2), whr(|x| x - 1), opaque()());
    let b: Box<dyn FnMut::(u8, u8) -> bool + Send> = Box::new(|a, b| a < b);
    let mut b = b;
    println!("{}", b(1, 2));
    let v: Vec::<u8> = vec![1];
    let d: &dyn Debug = &v;
    println!("{d:?}");
}
