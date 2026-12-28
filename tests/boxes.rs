// Box and Arc are types of their own wherever a program can tell.
use std::any::{type_name, Any, TypeId};
use std::fmt::{self, Debug, Display};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;
trait Speak { fn speak(&self) -> String; fn kind() -> &'static str where Self: Sized { "?" } }
struct Dog(u8);
impl Speak for Dog { fn speak(&self) -> String { format!("dog{}", self.0) } fn kind() -> &'static str { "dog" } }
impl<T: Speak + ?Sized> Speak for Box<T> { fn speak(&self) -> String { format!("[{}]", (**self).speak()) } fn kind() -> &'static str { "box" } }
impl<T: Speak> Speak for Rc<T> { fn speak(&self) -> String { format!("rc {}", (**self).speak()) } fn kind() -> &'static str { "rc" } }
impl<T: Speak> Speak for Arc<T> { fn speak(&self) -> String { format!("arc {}", self.as_ref().speak()) } fn kind() -> &'static str { "arc" } }
impl<T: Speak> Speak for Vec<T> { fn speak(&self) -> String { self.iter().map(|x| x.speak()).collect::<Vec<_>>().join("+") } }
impl Speak for i32 { fn speak(&self) -> String { format!("int {self}") } fn kind() -> &'static str { "i32" } }
fn hear<T: Speak>(x: &T) -> String { format!("{}:{}", T::kind(), x.speak()) }
trait Size { const N: usize; type Inner; fn inner_name() -> &'static str where Self::Inner: Sized { type_name::<Self::Inner>() } }
impl Size for u8 { const N: usize = 1; type Inner = u8; }
impl<T: Size> Size for Box<T> { const N: usize = 100 + T::N; type Inner = T; }
impl<T: Size> Size for Arc<T> { const N: usize = 200 + T::N; type Inner = Box<T>; }
trait Tag { fn tag(&self) -> &'static str; }
impl Tag for u8 { fn tag(&self) -> &'static str { "u8" } }
impl Tag for Box<u8> { fn tag(&self) -> &'static str { "Box<u8>" } }
impl Tag for Rc<u8> { fn tag(&self) -> &'static str { "Rc<u8>" } }
impl Tag for Arc<u8> { fn tag(&self) -> &'static str { "Arc<u8>" } }
struct Wrap<T>(T);
impl From<u8> for Wrap<Box<u8>> { fn from(x: u8) -> Self { Wrap(Box::new(x)) } }
impl From<u8> for Wrap<u8> { fn from(x: u8) -> Self { Wrap(x + 1) } }
impl<T: Debug> Debug for Wrap<T> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "Wrap<{}>({:?})", type_name::<T>(), self.0) } }
fn what(x: &dyn Any) -> &'static str {
    if x.is::<Box<i32>>() { "boxed" } else if x.is::<i32>() { "bare" } else if x.is::<Arc<i32>>() { "arc" } else if x.is::<Rc<i32>>() { "rc" } else { "other" }
}
trait Counter { fn bump(&mut self) -> u32; }
impl Counter for u32 { fn bump(&mut self) -> u32 { *self += 1; *self } }
impl<C: Counter> Counter for Box<C> { fn bump(&mut self) -> u32 { (**self).bump() * 10 } }
fn twice(mut c: impl Counter) -> u32 { c.bump(); c.bump() }
fn show(x: Box<dyn Display>) -> String { format!("{x:>4}") }
fn main() {
    println!("{} {} {}", type_name::<Box<i32>>(), type_name::<Arc<str>>(), type_name::<Rc<Option<Box<u8>>>>());
    println!("{:?} {:?}", PhantomData::<Box<u8>>, PhantomData::<Arc<Vec<Box<u8>>>>);
    println!("{} {}", TypeId::of::<Box<i32>>() == TypeId::of::<i32>(), TypeId::of::<Arc<i32>>() == TypeId::of::<Rc<i32>>());
    let (d, b, bb) = (Dog(1), Box::new(Dog(2)), Box::new(Box::new(Dog(3))));
    println!("{} {} {}", d.speak(), b.speak(), bb.speak());
    println!("{} {} {}", hear(&d), hear(&b), hear(&bb));
    println!("{} {}", hear(&Rc::new(Dog(4))), hear(&Arc::new(Box::new(Dog(5)))));
    println!("{} {}", hear(&5), hear(&Box::new(5)));
    println!("{}", hear(&vec![Box::new(Dog(6)), Box::new(Dog(7))]));
    let zoo: Vec<Box<dyn Speak>> = vec![Box::new(Dog(8)), Box::new(Box::new(9)), Box::new(Rc::new(Dog(9)))];
    for z in &zoo { print!("{} {} / ", z.speak(), (**z).speak()); }
    println!("{}", hear(&zoo[0]));
    println!("{} {} {} {}", <Box<Box<u8>> as Size>::N, Arc::<u8>::N, <Arc<Box<u8>> as Size>::inner_name(), Box::<u8>::inner_name());
    println!("{} {} {} {} {}", 1u8.tag(), Box::new(1u8).tag(), Rc::new(1u8).tag(), Arc::new(1u8).tag(), Arc::new(1u8).clone().tag());
    let (w, v): (Wrap<Box<u8>>, Wrap<u8>) = (5.into(), 5.into());
    println!("{:?} {:?}", w, v);
    println!("{} {} {} {}", what(&5i32), what(&Box::new(5i32)), what(&Arc::new(5i32)), what(&Rc::new(5i32)));
    let any: Box<dyn Any> = Box::new(5i32);
    println!("{} {} {:?}", what(&*any), what(&any), any.downcast::<i32>().map(|x| *x + 1).ok());
    let boxed: Box<dyn Any> = Box::new(Box::new(7i32));
    println!("{} {:?}", what(&*boxed), boxed.downcast_ref::<Box<i32>>().map(|b| **b));
    println!("{} {} {}", twice(1u32), twice(Box::new(1u32)), twice(Box::new(Box::new(1u32))));
    println!("{} {}", show(Box::new(7)), show(Box::new(Arc::new("x"))));
    let r: &Box<i32> = &Box::new(3);
    let n: i32 = **r + *Box::new(4);
    let bx: Box<Option<Rc<i32>>> = Box::new(Some(Rc::new(1)));
    let inner: Option<Rc<i32>> = *bx;
    let rb: Box<&i32> = Box::new(&n);
    println!("{} {:?} {}", n, inner, **rb + 1);
}
