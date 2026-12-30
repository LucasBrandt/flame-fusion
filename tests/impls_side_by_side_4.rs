// Boxes in Boxes of trait objects, parts of lists where every object has a method by that name, and names that
// went back and forth.
#![allow(warnings)]

mod w2 {
use std::{rc::Rc, cell::Cell, fmt::Debug};
#[derive(Debug, Clone, PartialEq, Default)] struct S(i32);
#[derive(Debug, Clone, Copy, PartialEq)] enum E { A, B(i32) }
struct G<T>(T);
trait W { fn w(&self) -> String; fn d(&self) -> String { format!("dflt {}", self.w()) } fn m(&mut self) -> String { format!("dm {}", self.w()) } fn by(self) -> String where Self: Sized { format!("dby {}", self.d()) } }
trait A { type O: Debug + Default; const K: usize; fn o(&self) -> Self::O; fn name() -> String { "dflt".to_string() } }
fn g<T: W + ?Sized>(x: &T) -> String { x.w() }
fn gv<T: W>(mut x: T) -> String { let a = x.m(); a + &x.by() }
fn mu<T: W + ?Sized>(x: &mut T) -> String { x.m() }
fn h<T: W + ?Sized>(x: &&T) -> String { x.w() + &(**x).d() }
fn dy(x: &dyn W) -> String { x.d() + &x.w() }
fn both<T: W>(x: &T) -> String { let y: &dyn W = x; format!("{} {}", y.w(), T::d(x)) }
fn cl<T: W>(f: impl Fn() -> T) -> String { f().w() }
struct H<'a, T: W>(&'a T);
fn ga<T: A>(x: &T) -> String { format!("{:?} {} {}", x.o(), T::K, T::name()) }
fn ks<T: A>(_: &T) -> String { (T::K + 1).to_string() }
fn tn<T: Debug>(x: T) -> String { format!("{:?}", x) }
fn f_i32_i32(x: i32) -> i32 { 1 }
fn f_i32_u8(x: i32) -> u8 { 2 }
fn f_i32_u(x: i32) -> () {  }
fn f_i32_S(x: i32) -> S { S(1) }
fn f_u8_i32(x: u8) -> i32 { 1 }
fn f_u8_u8(x: u8) -> u8 { 2 }
fn f_u8_u(x: u8) -> () {  }
fn f_u8_S(x: u8) -> S { S(1) }
fn f_S_i32(x: S) -> i32 { 1 }
fn f_S_u8(x: S) -> u8 { 2 }
fn f_S_u(x: S) -> () {  }
fn f_S_S(x: S) -> S { S(1) }
fn f_i32() -> i32 { 1 }
fn f_u8() -> u8 { 2 }
fn f_u() -> () {  }
fn f_S() -> S { S(1) }
impl W for () { fn w(&self) -> String { "w4".to_string() } fn d(&self) -> String { "d4".to_string() } fn by(self) -> String where Self: Sized { format!("by4 {}", self.w()) } }
impl W for fn(i32) { fn w(&self) -> String { "w6".to_string() } }
impl<T: W> W for (T,) { fn w(&self) -> String { format!("w7({})", self.0.w()) } fn d(&self) -> String { format!("d7({})", self.0.d()) } }
impl<T: W> W for Box<T> { fn w(&self) -> String { format!("w8({})", (&**self).w()) } fn m(&mut self) -> String { "m8".to_string() } fn by(self) -> String where Self: Sized { format!("by8 {}", self.w()) } }
impl<T: W> W for &T { fn w(&self) -> String { format!("w9({})", (**self).w()) } fn d(&self) -> String { format!("d9({})", (&**self).d()) } }
pub fn main() {
  {  let mut x: (Box<fn(i32)>,) = (Box::new(f_i32_u as fn(i32)),);
    println!("11 {}", both(&x));
  }
  { let mut t4 = (); let mut x: ((&(),),) = ((& t4,),);
    println!("23 {}", h(&&x));
  }
}
}

mod w3 {
trait W { fn w(&self) -> String; } impl W for () { fn w(&self) -> String { "()".into() } } impl W for i32 { fn w(&self) -> String { "i32".into() } } impl<T: W + ?Sized> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } }
pub fn main() { let x: Box<dyn W> = Box::new(Box::new(1)); println!("1 {}", x.w()); let x: Box<Box<dyn W>> = Box::new(Box::new(1)); println!("2 {}", x.w()); let x: Box<Box<dyn W>> = Box::new(Box::new(Box::new(1))); println!("3 {}", x.w()); let y = Box::new(1); let x: Box<Box<dyn W>> = Box::new(Box::new(y)); println!("4 {}", x.w()); let x: Option<Box<dyn W>> = Some(Box::new(Box::new(1))); println!("5 {}", x.unwrap().w()); let x: Vec<Box<dyn W>> = vec![Box::new(Box::new(1)), Box::new(1)]; println!("6 {} {}", x[0].w(), x[1].w()); let x: (Box<dyn W>, i32) = (Box::new(Box::new(1)), 1); println!("7 {}", x.0.w()); let x: Box<(i32, Box<dyn W>)> = Box::new((1, Box::new(Box::new(1)))); println!("8 {}", x.1.w()); }
}

mod w4 {
trait W { fn w(&self) -> String; fn d(&self) -> String { format!("dflt {}", self.w()) } }
impl W for u8 { fn w(&self) -> String { "u8".into() } } impl<T: W> W for [T] { fn w(&self) -> String { "[]".into() } fn d(&self) -> String { "d []".into() } } impl<T: W> W for &mut [T] { fn w(&self) -> String { "&mut []".into() } fn d(&self) -> String { "d &mut []".into() } } impl<T: W> W for (T,) { fn w(&self) -> String { "(,)".into() } }
trait N { fn n(&self) -> String; } impl<T: W + ?Sized> N for T { fn n(&self) -> String { self.w() + &self.d() } }
pub fn main() { let mut a = [1u8, 2, 3]; let x = &mut a[1..]; println!("{} {}", x.d(), x.n()); println!("{} {}", W::d(&x), N::n(&x)); println!("{}", a[..2].d()); println!("{}", (1u8,).n()); }
}

fn main() {
    w2::main();
    w3::main();
    w4::main();
}
