// deref() called by name, on references too, and on what a type parameter stands for.
use std::ops::{Deref, DerefMut};
trait Bytes: Deref<Target = [u8]> { fn size(&self) -> usize { self.deref().len() } fn first(&self) -> u8 { self.deref()[0] } }
trait BytesMut: Bytes + DerefMut { fn bump(&mut self) { self.deref_mut()[0] += 1; } }
impl Bytes for &mut [u8] {}
impl BytesMut for &mut [u8] {}
impl Bytes for &[u8] {}
impl Bytes for Vec<u8> {}
impl BytesMut for Vec<u8> {}
fn go<B: BytesMut>(mut b: B) -> usize { b.bump(); let n = b.deref()[0]; b.deref_mut()[1] = n; b.size() + b.first() as usize }
fn val<T: Deref>(t: T) -> usize where T::Target: Copy + Into<u64> { let x = *t.deref(); let y: u64 = x.into(); y as usize }
fn put<T: DerefMut<Target = u32>>(mut t: T) -> u32 { *t.deref_mut() += 1; let r = &mut t; *r.deref_mut() += 1; *t.deref() }
trait As<T> { fn as_(self) -> T; }
impl As<f64> for i32 { fn as_(self) -> f64 { self as f64 + 0.5 } }
impl As<u8> for i32 { fn as_(self) -> u8 { self as u8 } }
fn diff<T: As<f64> + std::ops::Sub<Output = T>>(a: T, b: T) -> f64 { (a - b).as_() }
fn main() {
    let mut a = [1u8, 2, 3];
    println!("{} {:?}", go(&mut a[..]), a);
    println!("{} {}", (&a[1..]).size(), go(vec![7u8, 8]));
    println!("{} {} {}", val(&5u32), val(&mut 6u32), val(Box::new(7u32)));
    let mut n = 1;
    println!("{} {} {n}", put(&mut n), put(Box::new(8)));
    println!("{}", diff(5, 2));
    let mut b = Box::new(String::from("ab"));
    b.deref_mut().push('c');
    println!("{} {}", b.deref().capacity() > 2, b.deref());
    let mut b = Box::new(5);
    *b.deref_mut() += 1;
    let c = b.deref();
    println!("{} {}", c, b);
}
