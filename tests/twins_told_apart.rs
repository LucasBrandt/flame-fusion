// Pointers, errors and function types that are one type in Ruby, with impls that differ.
use std::any::*; use std::fmt::Debug; use std::error::Error; use std::marker::PhantomData;
trait K { const C: u8; type O: Debug + Default; fn k(&self) -> String; fn mk() -> Self::O { Self::O::default() } }
impl<T> K for *const T { const C: u8 = 1; type O = u8; fn k(&self) -> String { "const".into() } } impl<T> K for *mut T { const C: u8 = 2; type O = String; fn k(&self) -> String { "mut".into() } }
impl K for Box<dyn Error> { const C: u8 = 3; type O = u8; fn k(&self) -> String { format!("e {self}") } } impl K for Box<dyn Error + Send> { const C: u8 = 4; type O = i8; fn k(&self) -> String { format!("es {self}") } } impl K for Box<dyn Error + Send + Sync> { const C: u8 = 5; type O = (); fn k(&self) -> String { format!("ess {self}") } }
impl K for fn(i32) -> i32 { const C: u8 = 6; type O = u8; fn k(&self) -> String { format!("fn {}", self(1)) } } impl K for unsafe fn(i32) -> i32 { const C: u8 = 7; type O = bool; fn k(&self) -> String { format!("unsafe {}", unsafe { self(1) }) } } impl K for extern "C" fn(i32) -> i32 { const C: u8 = 8; type O = char; fn k(&self) -> String { format!("c {}", self(1)) } }
impl K for &dyn Fn(i32) -> i32 { const C: u8 = 9; type O = u8; fn k(&self) -> String { format!("dyn {}", self(1)) } } impl K for &mut dyn FnMut(i32) -> i32 { const C: u8 = 10; type O = u16; fn k(&self) -> String { "dynmut".into() } }
impl<T: K> K for PhantomData<T> { const C: u8 = 100 + T::C; type O = Option<T::O>; fn k(&self) -> String { "ph".into() } } impl<T: K> K for Vec<T> { const C: u8 = 50 + T::C; type O = Vec<T::O>; fn k(&self) -> String { self.iter().map(|x| x.k()).collect::<Vec<_>>().join(",") } }
impl<T: K, const N: usize> K for [T; N] { const C: u8 = N as u8; type O = (T::O, T::O); fn k(&self) -> String { format!("{N}") } } impl<T: K> K for Option<T> { const C: u8 = 30 + T::C; type O = T::O; fn k(&self) -> String { self.as_ref().map_or("none".into(), |x| x.k()) } }
fn s<T: K + 'static>(x: T) { println!("{} {} {:?} {} {}", x.k(), T::C, T::mk(), type_name::<T>(), type_name::<T::O>()); }
fn r<T: K>(x: T) { println!("{} {} {:?}", x.k(), T::C, T::mk()); }
fn add(x: i32) -> i32 { x + 1 } unsafe fn uadd(x: i32) -> i32 { x + 2 } extern "C" fn cadd(x: i32) -> i32 { x + 3 }
fn main() {
    let mut a = 1; s(&a as *const i32); s(&mut a as *mut i32); s(vec![&a as *const i32]); s(Some(&mut a as *mut i32)); s(PhantomData::<*const u8>); s(PhantomData::<*mut u8>); s([&a as *const i32; 3]);
    s(Box::<dyn Error>::from("x")); s(Box::<dyn Error + Send + Sync>::from("y")); let e: Box<dyn Error + Send> = Box::<dyn Error + Send + Sync>::from("z"); s(e); s(Vec::<Box<dyn Error + Send>>::new());
    s(add as fn(i32) -> i32); s(uadd as unsafe fn(i32) -> i32); s(add as unsafe fn(i32) -> i32); s(cadd as extern "C" fn(i32) -> i32); s(vec![add as fn(i32) -> i32, |x| x * 9]);
    let f = |x| x + a; r(&f as &dyn Fn(i32) -> i32); let mut g = |x| x + a; r(&mut g as &mut dyn FnMut(i32) -> i32);
    let v: Vec<Box<dyn Any>> = vec![Box::new(&1 as *const i32), Box::new(add as fn(i32) -> i32), Box::new(uadd as unsafe fn(i32) -> i32), Box::new(std::ptr::null_mut::<i32>())];
    for x in &v { println!("{} {} {} {}", x.is::<*const i32>(), x.is::<*mut i32>(), x.is::<fn(i32) -> i32>(), x.is::<unsafe fn(i32) -> i32>()); }
}
