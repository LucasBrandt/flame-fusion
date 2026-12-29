use std::ops::*;
struct W(i32); impl Deref for W { type Target = i32; fn deref(&self) -> &i32 { println!("r"); &self.0 } }
impl DerefMut for W { fn deref_mut(&mut self) -> &mut i32 { println!("w"); &mut self.0 } }
fn main() { let mut b = Box::new(W(1)); println!("{}", **b); **b += 1; **b = 3; let r = &mut **b; *r = 4; let q: &mut i32 = &mut b; *q = 7; let z = &**b; println!("{z} {}", b.0); println!("{}", b.abs()); let i: i32 = **b; println!("{i}"); let w = &mut b; ***w = 1; let u: &mut W = &mut b; **u += 1; }
