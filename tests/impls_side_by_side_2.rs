// More of impls_side_by_side: a &mut that is a cell, units and Boxes as trait objects, methods that one impl leaves to the trait,
// and type parameters that are Sized for what else is asked of them.
#![allow(warnings)]

mod m1 {
trait W { fn w(&self) -> String; fn by(self) -> String where Self: Sized { self.w() } fn m(&mut self) -> String { "m".into() } }
impl W for u8 { fn w(&self) -> String { "u8".into() } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("&mut {}", (**self).w()) } } impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
fn mu<T: W>(x: &mut T) -> String { x.m() }
pub fn main() { let mut u = 2u8; let mut a = &mut u; println!("{}", (&a).by()); println!("{}", <&mut u8>::w(&a)); println!("{}", Some(&a).map(<&mut u8>::w).unwrap()); println!("{}", Some(&a).map(W::w).unwrap()); println!("{}", mu(&mut a)); let b = &a; let mut c = b; println!("{}", mu(&mut c)); println!("{}", b.by()); }
}

mod m2 {
use std::rc::Rc; trait W { fn w(&self) -> String; fn d(&self) -> String { format!("dflt {}", self.w()) } }
impl W for () { fn w(&self) -> String { "()".into() } } impl W for i32 { fn w(&self) -> String { "i32".into() } } impl<T: W> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } } impl<T: W> W for Option<T> { fn w(&self) -> String { "opt".into() } }
pub fn main() { let x: Box<dyn W> = Box::new(()); println!("{} {}", x.w(), x.d()); let x: Rc<dyn W> = Rc::new(Box::new(())); println!("{} {}", x.w(), x.d()); let v: Vec<Box<dyn W>> = vec![Box::new(()), Box::new(None::<i32>), Box::new(1)]; for y in &v { println!("{} {}", y.w(), y.d()); } let mut z: Option<Box<dyn W>> = Some(Box::new(())); println!("{}", z.take().map(|q| q.w()).unwrap()); println!("{}", z.is_none()); }
}

mod m3 {
trait W { fn w(&self) -> String; }
impl W for u8 { fn w(&self) -> String { "u8".into() } } impl<T: W> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } } impl<T: W> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
fn dy(x: &dyn W) -> String { x.w() }
pub fn main() { let t = Box::new(Box::new(3u8)); let x = &t; println!("{} {} {}", dy(&x), dy(x), dy(&*t)); let y: &dyn W = &x; println!("{}", y.w()); let b: Box<dyn W> = Box::new(x); println!("{}", b.w()); println!("{}", dy(&&&t)); }
}

mod m4 {
trait A { fn name() -> String { "dflt".into() } fn d(&self) -> String { "d".into() } fn w(&self) -> String; }
impl A for i32 { fn w(&self) -> String { "i32".into() } } impl<T: A> A for Vec<T> { fn w(&self) -> String { "Vec".into() } } impl<T: A> A for [T] { fn name() -> String { format!("[{}]", T::name()) } fn d(&self) -> String { "d[]".into() } fn w(&self) -> String { "[]".into() } } impl<T: A + ?Sized> A for &T { fn name() -> String { format!("&{}", T::name()) } fn d(&self) -> String { format!("d&{}", (**self).d()) } fn w(&self) -> String { format!("&{}", (**self).w()) } }
fn ga<T: A + ?Sized>(x: &T) -> String { T::name() + &x.d() + &x.w() }
pub fn main() { let v = vec![1]; println!("{} {} {}", ga(&v), ga(&v[..]), ga(&&v)); println!("{} {} {}", <Vec<i32>>::name(), <[i32]>::name(), <&Vec<i32> as A>::name()); println!("{} {} {}", v.d(), v[..].d(), (&&v).d()); let r = &v; println!("{} {}", r.d(), r.w()); println!("{}", Some(&r).map(<&Vec<i32>>::w).unwrap()); println!("{}", Some(&r).map(<&Vec<i32>>::d).unwrap()); println!("{}", Some(&v).map(<Vec<i32>>::d).unwrap()); println!("{}", Some(&v[..]).map(<[i32]>::d).unwrap()); println!("{}", Some(&v[..]).map(A::d).unwrap());}
}

mod n1 {
use std::marker::PhantomData;
trait Config: Sized { const X: usize; fn v() -> usize { Addr::<Self>::BITS + Self::X } } trait Sub: Config { fn u(&self) -> usize { Addr::<Self>::BITS } } trait Cl: Clone { fn c(&self) -> usize { Pk::<Self>::B } }
struct Addr<C: Config>(PhantomData<C>); trait Pack<C: Config>: Sized { const BITS: usize; } impl<C: Config> Pack<C> for Addr<C> { const BITS: usize = 7 + C::X; } struct Pk<T>(T); impl<T> Pk<T> { const B: usize = 9; }
struct D; impl Config for D { const X: usize = 1; } impl Sub for D {} impl Cl for u8 {} pub fn main() { println!("{} {} {}", D::v(), D.u(), 1u8.c()); }
}

fn main() {
    m1::main();
    m2::main();
    m3::main();
    m4::main();
    n1::main();
}
