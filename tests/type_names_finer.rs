#![allow(dead_code)]
use std::any::type_name;
use std::fmt::Debug;
use std::error::Error;
use std::future::Future;
use std::pin::Pin;
trait TrL<'a> {}
trait TrT<T: ?Sized> { type A; }
trait Plain {}
struct S<'a>(&'a u8);
struct W<T: ?Sized>(Box<T>);
struct L<'a, T: ?Sized>(&'a T);
type Al<'a> = fn(&'a u8) -> S<'a>;
type R<'a> = &'a str;
macro_rules! t { ($($t:ty),* $(,)?) => { $(println!("{}", type_name::<$t>());)* } }
fn main() {
    t!(*const u8, *mut u8, *const *mut [u8], *const dyn Debug, Option<*const str>);
    t!(fn(), unsafe fn(), extern "C" fn(i32) -> i32, unsafe extern "C" fn(*const u8), extern "system" fn());
    t!(fn(&u8), fn(&'static u8), for<'a> fn(&'a u8, &u8) -> &'a u8, fn(S), fn(S<'static>), fn(&mut u8) -> S<'_>);
    t!(for<'a> fn(fn(&'a u8) -> &'a u8), fn(for<'a> fn(&'a u8) -> &'a u8), fn(fn(&u8), &u8));
    t!(dyn Fn(), dyn FnMut(u8), dyn FnOnce(u8, &str) -> String, dyn Fn(&u8) -> &u8, dyn for<'a> Fn(&'a u8, &'static u8) -> &'a u8);
    t!(dyn Fn() + Send, dyn Fn(&u8) + Send + Sync + 'static, Box<dyn FnOnce() + Send>, dyn Fn((u8,)) -> (), dyn Fn() -> ());
    t!(dyn TrL<'static>, dyn for<'a> TrL<'a>, dyn TrT<u8, A = &'static u8>, dyn for<'a> TrT<&'a u8, A = &'a u8>, dyn for<'a> TrT<&'a u8, A = S<'a>> + Send);
    t!(dyn Plain, dyn Plain + Send, dyn Plain + 'static, dyn Send, dyn Send + Sync, dyn Error + Send + Sync, dyn Sync + Send + Unpin);
    t!(fn(&dyn Plain), fn(&(dyn Plain + 'static)), fn(Box<dyn Plain>), fn(Box<dyn Plain + '_>), &dyn Plain, &'static mut dyn Plain, &(dyn Plain + Send), &mut (dyn Fn() + Send));
    t!(Pin<&mut u8>, Pin<Box<dyn Future<Output = u8>>>, Pin<Box<dyn Future<Output = u8> + Send>>, dyn Iterator<Item = u8>, Box<dyn Iterator<Item = &'static str> + Send>);
    t!(fn(Al<'static>), for<'a> fn(Al<'a>), fn(R), fn(R<'static>) -> R<'_>, Al<'static>, R<'static>);
    t!(fn() -> !, fn(u8) -> (u8,), Option<fn(&str) -> bool>, [fn(&u8); 2], fn([&u8; 2]), fn(&[&u8]), fn((&u8, &u8)), (fn(&u8), fn(&u8)));
    t!(fn(L<dyn Plain>), fn(W<dyn Plain>), fn(std::fmt::Formatter), fn(&std::fmt::Formatter<'_>) -> std::borrow::Cow<'static, str>);
    t!(fn(*const &u8), *const fn(&u8), *const (dyn Plain + Send), *mut dyn Fn(), &*const u8, *const dyn Fn() , fn(*const dyn Plain));
    t!(fn(dyn Fn(&u8)), fn(Box<dyn for<'a> Fn(&'a u8)>), for<'a> fn(Box<dyn Fn(&'a u8)>), fn(&u8, Box<dyn Fn(&u8, &u8)>));
    t!(std::sync::atomic::Ordering, std::cmp::Ordering, Option<std::sync::atomic::Ordering>);
    t!(dyn std::any::Any, dyn std::any::Any + Send, dyn AsRef<str>, dyn PartialEq<u8>, dyn ToString, dyn std::io::Write, dyn std::hash::Hasher);
}
