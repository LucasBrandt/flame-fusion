// The same as self_in_a_box_everywhere.rs, in a program where a Box of a number is an object.
use std::rc::Rc;
#[derive(Debug, Clone, Copy)] enum D { L, N(i8) }
#[derive(Debug, Clone, Copy)] struct S(i32);
trait W { fn w(&self) -> String; fn bx(self: Box<Self>) -> String; fn rx(self: Rc<Self>) -> String; }
impl W for D { fn w(&self) -> String { format!("d{self:?}") } fn bx(self: Box<Self>) -> String { format!("bd{self:?}") } fn rx(self: Rc<Self>) -> String { format!("rd{self:?}") } }
impl W for S { fn w(&self) -> String { format!("d{self:?}") } fn bx(self: Box<Self>) -> String { format!("bs{self:?}") } fn rx(self: Rc<Self>) -> String { format!("rs{self:?}") } }
impl<T: W> W for Box<T> { fn w(&self) -> String { format!("box {}", (**self).w()) } fn bx(self: Box<Self>) -> String { format!("bbox {}", self.w()) } fn rx(self: Rc<Self>) -> String { format!("rbox {}", self.w()) } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("mut {}", (**self).w()) } fn bx(self: Box<Self>) -> String { format!("bmut {}", self.w()) } fn rx(self: Rc<Self>) -> String { format!("rmut {}", self.w()) } }
impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("ref {}", (**self).w()) } fn bx(self: Box<Self>) -> String { format!("bref {}", self.w()) } fn rx(self: Rc<Self>) -> String { format!("rref {}", self.w()) } }
fn gx<T: W>(x: T) -> String { Box::new(x).bx() }
fn gw<T: W>(x: Box<T>) -> String { x.bx() }
fn gz<T: W>(x: Box<T>) -> String { T::bx(x) }
fn gr<T: W>(x: T) -> String { Rc::new(x).rx() }
fn gs<T: W>(x: T) -> String { T::rx(Rc::new(x)) }
fn gd<'a, T: W + 'a>(x: T) -> String { let b: Box<dyn W + 'a> = Box::new(x); b.bx() }
fn ge<'a, T: W + 'a>(x: T) -> String { let b: Rc<dyn W + 'a> = Rc::new(x); b.rx() }
macro_rules! all { ($x:expr) => {
    println!("{}, {}, {}, {}", gx($x), gw(Box::new($x)), gz(Box::new($x)), Box::new($x).bx());
    println!("{}, {}, {}", gr($x), gs($x), Rc::new($x).rx());
    println!("{}, {}", gd($x), ge($x));
} }
fn main() {
    let first = Box::new(5);
    let place: *const i32 = &*first;
    let moved = first;
    println!("{}", place == &*moved as *const i32);
    let mut d = D::L;
    all!(d);
    all!(&d);
    all!(&mut d);
    all!(&mut &d);
    all!(&&mut d);
    all!(&mut &mut d);
    let mut s = S(1);
    all!(s);
    all!(&s);
    all!(&mut s);
    all!(&mut &mut s);
    let mut b = Box::new(D::N(1));
    all!(b.clone());
    all!(&b);
    all!(&mut b);
    all!(&*b);
    all!(&mut *b);
    let mut list = vec![D::N(2)];
    all!(&mut list[0]);
    for x in &mut list { all!(&mut *x); }
    let mut pair = (D::N(3), S(4));
    all!(&mut pair.0);
    all!(&mut pair.1);
    let x: &mut dyn W = &mut d;
    all!(&mut *x);
    let x: &dyn W = &d;
    all!(x);
    let mut x: Box<dyn W> = Box::new(D::N(5));
    all!(&mut *x);
    all!(&*x);
    let mut x: Box<dyn W> = Box::new(Box::new(D::N(6)));
    all!(&mut *x);
    println!("{}", x.bx());
}
