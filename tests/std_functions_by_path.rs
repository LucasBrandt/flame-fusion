use std::sync::Arc;
use std::rc::Rc;
trait Link { type Handle; fn from_raw(p: *const u8) -> Self::Handle; fn new(x: u8) -> Self::Handle; }
struct Io(u8);
impl Link for Arc<Io> {
    type Handle = Arc<Io>;
    fn from_raw(p: *const u8) -> Arc<Io> { println!("mine"); let a = unsafe { Arc::from_raw(p as *const Io) }; a }
    fn new(x: u8) -> Arc<Io> { println!("mine too"); Arc::new(Io(x)) }
}
trait Make { fn with_capacity(n: usize) -> Self; fn default() -> Self; }
impl Make for Vec<u8> { fn with_capacity(n: usize) -> Self { println!("mine"); let mut v = Vec::with_capacity(n); v.push(1); v } fn default() -> Self { vec![3] } }
impl Make for String { fn with_capacity(n: usize) -> Self { println!("mine"); let mut v = String::with_capacity(n); v.push('a'); v } fn default() -> Self { "z".to_string() } }
impl Make for Option<u8> { fn with_capacity(_: usize) -> Self { Some(1) } fn default() -> Self { Some(2) } }
trait More { fn len(&self) -> usize; fn push(&mut self, x: u8); fn take(&mut self) -> Self; fn pow(self, n: u32) -> u32; fn abs(self) -> u32; fn into_raw(b: Self) -> u8; fn into_inner(self) -> u8; }
impl More for Vec<u8> { fn len(&self) -> usize { 99 } fn push(&mut self, _: u8) { println!("no") } fn take(&mut self) -> Self { vec![] } fn pow(self, _: u32) -> u32 { 98 } fn abs(self) -> u32 { 97 } fn into_raw(_: Self) -> u8 { 1 } fn into_inner(self) -> u8 { 1 } }
impl More for Option<u8> { fn len(&self) -> usize { 99 } fn push(&mut self, _: u8) { println!("no") } fn take(&mut self) -> Self { Some(77) } fn pow(self, _: u32) -> u32 { 98 } fn abs(self) -> u32 { 97 } fn into_raw(_: Self) -> u8 { 1 } fn into_inner(self) -> u8 { 1 } }
impl More for u8 { fn len(&self) -> usize { 99 } fn push(&mut self, _: u8) { println!("no") } fn take(&mut self) -> Self { 77 } fn pow(self, _: u32) -> u32 { 98 } fn abs(self) -> u32 { 97 } fn into_raw(_: Self) -> u8 { 1 } fn into_inner(self) -> u8 { 1 } }
impl More for Box<u8> { fn len(&self) -> usize { 99 } fn push(&mut self, _: u8) { println!("no") } fn take(&mut self) -> Self { Box::new(77) } fn pow(self, _: u32) -> u32 { 98 } fn abs(self) -> u32 { 97 } fn into_raw(_: Self) -> u8 { 1 } fn into_inner(self) -> u8 { 1 } }
#[cfg(any())] impl More for [u8] { fn len(&self) -> usize { 99 } fn push(&mut self, _: u8) { println!("no") } fn take(&mut self) -> Self { todo!() } fn pow(self, _: u32) -> u32 { 98 } fn abs(self) -> u32 { 97 } fn into_raw(_: Self) -> u8 { 1 } fn into_inner(self) -> u8 { 1 } }
fn more() {
    let mut v = vec![1u8, 2];
    Vec::push(&mut v, 3);
    println!("{} {}", Vec::len(&v), More::len(&v));
    let mut o = Some(5u8);
    println!("{:?} {:?} {}", Option::take(&mut o), o, Option::<u8>::len(&o));
    println!("{} {} {}", u8::pow(3, 2), u8::abs(3), u8::len(&3));
    println!("{} {}", unsafe { *Box::from_raw(Box::into_raw(Box::new(6u8))) }, More::into_raw(Box::new(3u8)));
    println!("{:?}", vec![Io(1), Io(2)].into_iter().map(Arc::new).map(|x| x.0).collect::<Vec<_>>());
    println!("{:?} {:?}", vec![2usize, 3].into_iter().map(Vec::<u8>::with_capacity).collect::<Vec<_>>(), [String::with_capacity].map(|f| f(3)));
}
impl From<Io> for u8 { fn from(x: Io) -> u8 { x.0 + 100 } }
impl From<Io> for String { fn from(x: Io) -> String { "x".repeat(x.0 as usize) } }
fn main() { println!("{} {} {}", u8::from(Io(3)), u8::from(true), String::from(Io(2))); more();
    let a = Arc::new(Io(3));
    let p = Arc::into_raw(a);
    let b = <Arc<Io> as Link>::from_raw(p as *const u8);
    println!("{}", b.0);
    let r = Arc::new(5);
    let r = unsafe { Arc::from_raw(Arc::into_raw(r)) };
    println!("{r}");
    println!("{}", <Arc<Io> as Link>::new(4).0);
    let r = Rc::new(6);
    println!("{}", unsafe { Rc::from_raw(Rc::into_raw(r)) });
    let v: Vec<u8> = Vec::with_capacity(4);
    println!("{v:?} {:?}", <Vec<u8> as Make>::with_capacity(3));
    let v = Vec::<u8>::with_capacity(4);
    println!("{v:?}");
    let s = String::with_capacity(4);
    println!("{s:?} {:?}", <String as Make>::with_capacity(3));
    println!("{:?}", <Option<u8>>::with_capacity(3));
}
