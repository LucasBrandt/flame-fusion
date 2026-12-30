use std::mem::ManuallyDrop;
fn main() { g(); let mut m = ManuallyDrop::new(Some(4u8)); m.take(); println!("{:?}", *m); *m = Some(3); if let Some(x) = m.as_mut() { *x += 1 } println!("{:?}", *m); }
struct H { m: ManuallyDrop<Option<u8>> }
fn f(h: &mut H, r: &mut ManuallyDrop<Option<u8>>) { h.m.take(); r.replace(8); h.m.get_or_insert(3); let x: &mut Option<u8> = r; x.take(); }
#[derive(Debug)] enum E { A, B } impl E { fn flip(&mut self) { *self = E::B } }
#[allow(dead_code)] fn g() { let mut h = H { m: ManuallyDrop::new(Some(1)) }; let mut r = ManuallyDrop::new(None); f(&mut h, &mut r); println!("{:?} {:?}", h.m, r); let mut e = ManuallyDrop::new(E::A); println!("{:?}", e); e.flip(); println!("{:?}", e); let mut n = ManuallyDrop::new(5u8); n.add_assign(1); println!("{:?}", *n); }
use std::ops::AddAssign;
