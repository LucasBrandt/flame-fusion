use std::fmt::Debug;
struct S<T: ?Sized> { a: u8, b: T }
trait Tr { fn n(&self) -> u32; fn up(&mut self); }
impl Tr for u8 { fn n(&self) -> u32 { *self as u32 } fn up(&mut self) { *self += 1; } }
impl Tr for String { fn n(&self) -> u32 { self.len() as u32 } fn up(&mut self) { self.push('!'); } }
fn main() {
    let v = S { a: 1, b: 5u8 };
    { let r: &S<dyn Tr> = &v; let r2: &S<dyn Debug> = &v; let r3: &S<dyn Tr> = &v; println!("{} {:?} {} {}", r.b.n(), &r2.b, r3.b.n(), r.a); }
    println!("{}", v.b + 1);
    let mut s = S { a: 1, b: String::from("ab") };
    { let r: &mut S<dyn Tr> = &mut s; r.b.up(); r.a += 5; println!("{} {}", r.b.n(), r.a); }
    println!("{} {} {}", s.b, s.b.len(), s.a); s.b.push('x'); let t = s.b; println!("{t}");
}
