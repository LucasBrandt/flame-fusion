#![allow(dead_code, unused)]
use std::any::{Any, TypeId};
use std::error::Error;
use std::pin::Pin;
use std::sync::atomic;
trait Tr<'a> {} trait Two<'a, 'b> { fn get(&'a self) -> &'b str; } trait P<T: ?Sized> {}
struct S<'a>(&'a u8); struct W<T>(T);
type A1<'a> = fn(&'a u8); type A2 = fn(&u8); type G<T> = fn(T, &T);
fn id<T: Any>(_: &T) -> TypeId { TypeId::of::<T>() }
fn t<T: 'static + ?Sized>() -> TypeId { TypeId::of::<T>() }
fn wrapped<T: 'static>() -> TypeId { TypeId::of::<fn(&T) -> W<T>>() }
macro_rules! all { ($($x:ty),* $(,)?) => { { let l: Vec<(TypeId, &str)> = vec![$((TypeId::of::<$x>(), stringify!($x))),*]; l } } }
fn f1() {} fn f2() {}
fn main() {
    let l = all!(*const u8, *mut u8, *const *mut u8, *mut *const u8, fn(), unsafe fn(), extern "C" fn(), unsafe extern "C" fn(), fn() -> !, fn() -> (),
        fn(&u8), fn(&'static u8), for<'a> fn(&'a u8), A1<'static>, A2, G<u8>, fn(u8, &u8), G<&'static u8>, fn(&'static u8, &&'static u8), for<'a> fn(&'a u8, &'a &'static u8),
        fn(&u8, &u8), for<'a> fn(&'a u8, &'a u8), for<'a, 'b> fn(&'b u8, &'a u8), for<'a> fn(&'a u8, &'static u8), fn(&u8) -> &u8, for<'a> fn(&'a u8) -> &'static u8,
        for<'a, 'b> fn(&'a u8, &'b u8) -> &'a u8, for<'a, 'b> fn(&'a u8, &'b u8) -> &'b u8, for<'a, 'b> fn(&'b u8, &'a u8) -> &'b u8,
        for<'a> fn(fn(&'a u8)), fn(for<'a> fn(&'a u8)), fn(fn(&u8)), fn(S), fn(S<'static>), fn(S<'_>) -> S<'_>, fn(S<'_>) -> S<'static>, fn(&u8) -> S,
        fn(&dyn P<u8>), fn(&(dyn P<u8> + 'static)), for<'a> fn(&'a (dyn P<u8> + 'a)), for<'a, 'b> fn(&'a (dyn P<u8> + 'b)), fn(Box<dyn P<u8>>), fn(Box<dyn P<u8> + '_>),
        dyn Tr<'static>, dyn for<'a> Tr<'a>, dyn for<'b> Tr<'b>, dyn for<'a> Two<'a, 'a>, dyn for<'a, 'b> Two<'a, 'b>, dyn for<'a> Two<'a, 'static>, dyn for<'a, 'b> Two<'b, 'a>,
        dyn P<&'static u8>, dyn for<'a> P<&'a u8>, dyn P<fn(&u8)>, dyn P<fn(&'static u8)>, dyn for<'a> P<fn(&'a u8)>, dyn for<'a> P<dyn Tr<'a>>,
        dyn Fn(), dyn FnMut(), dyn FnOnce(), dyn Fn() + Send, dyn Fn(&u8), dyn Fn(&'static u8), dyn for<'a> Fn(&'a u8, &'a u8), dyn Fn(&u8, &u8), Box<dyn Fn(&u8) -> &u8>, Box<dyn for<'x> Fn(&'x u8) -> &'x u8>,
        dyn Error, dyn Error + Send, dyn Error + Sync, dyn Error + Send + Sync, dyn Error + Sync + Send, dyn Send, dyn Sync, dyn Send + Sync, dyn Sync + Send, dyn Any, dyn Any + Send,
        &'static mut u8, Pin<&'static mut u8>, &'static u8, Pin<&'static u8>, Pin<Box<u8>>, Box<u8>, atomic::Ordering, std::cmp::Ordering, Option<atomic::Ordering>, Option<std::cmp::Ordering>,
        dyn Iterator<Item = u8>, dyn Iterator<Item = u8> + Send, Box<dyn std::future::Future<Output = u8>>, Pin<Box<dyn std::future::Future<Output = u8>>>, [fn(&u8); 2], [fn(&'static u8); 2], W<fn(&u8)>, W<fn(&'static u8)>, W<*const u8>, W<*mut u8>);
    for (i, a) in l.iter().enumerate() { let same: Vec<&str> = l[..i].iter().filter(|b| a.0 == b.0).map(|b| b.1).collect(); if !same.is_empty() { println!("{} = {:?}", a.1, same); } }
    println!("{} of {}", l.iter().map(|x| x.0).collect::<std::collections::HashSet<_>>().len(), l.len());
    println!("{} {}", wrapped::<u8>() == t::<fn(&u8) -> W<u8>>(), wrapped::<&'static u8>() == t::<fn(&&'static u8) -> W<&'static u8>>());
    let c1 = |x: u8| x; let c2 = |x: u8| x; println!("{} {} {}", id(&c1) == id(&c1), id(&c1) == id(&c2), id(&f1) == id(&f2)); println!("{} {}", id(&f1) == id(&f1), id(&(f1 as fn())) == t::<fn()>());
    println!("{} {}", id(&Some::<u8>) == id(&Some::<u8>), id(&Some::<u8>) == id(&Some::<u16>));
    println!("{}", id(&atomic::Ordering::SeqCst) == t::<atomic::Ordering>()); println!("{}", id(&std::cmp::Ordering::Less) == t::<std::cmp::Ordering>());
    let x = 5u8; let p: Box<dyn Any> = Box::new(&raw const x); println!("{} {} {:?}", p.is::<*const u8>(), p.is::<*mut u8>(), p.downcast_ref::<*mut u8>().is_some());
    let f: Box<dyn Any> = Box::new(f1 as fn()); println!("{} {} {}", f.is::<fn()>(), f.is::<unsafe fn()>(), f.is::<extern "C" fn()>());
    fn takes(x: &u8) -> &u8 { x } let f: Box<dyn Any> = Box::new(takes as fn(&u8) -> &u8); println!("{} {}", f.is::<fn(&u8) -> &u8>(), f.is::<fn(&'static u8) -> &'static u8>());
    if let Some(g) = f.downcast_ref::<fn(&u8) -> &u8>() { println!("{}", g(&7)); }
    let g: fn(&'static u8) -> &'static u8 = takes; println!("{}", id(&g) == t::<fn(&'static u8) -> &'static u8>());
    let b: Box<dyn Any> = Box::new(Box::new(|x: &u8| *x) as Box<dyn Fn(&u8) -> u8>); println!("{} {} {}", b.is::<Box<dyn Fn(&u8) -> u8>>(), b.is::<Box<dyn Fn(&'static u8) -> u8>>(), b.is::<Box<dyn FnMut(&u8) -> u8>>());
    let e: Box<dyn Any> = Box::new(Box::<dyn Error + Send + Sync>::from("x")); println!("{} {}", e.is::<Box<dyn Error>>(), e.is::<Box<dyn Error + Send + Sync>>());
    println!("{}", x.type_id() == t::<u8>()); println!("{}", c1.type_id() == id(&c1)); println!("{}", (&c1 as &dyn Any).type_id() == id(&c1));
}
