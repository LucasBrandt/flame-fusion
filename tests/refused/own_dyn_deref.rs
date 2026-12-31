// refused: a `U` as a `dyn Deref` is not supported
use std::ops::{Deref, DerefMut}; use std::fmt;
struct U(i32); impl Deref for U { type Target = i32; fn deref(&self) -> &i32 { &self.0 } } impl DerefMut for U { fn deref_mut(&mut self) -> &mut i32 { &mut self.0 } }
impl fmt::Display for U { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "a U") } }
fn main() { let b: Box<dyn Deref<Target = i32>> = Box::new(U(4)); println!("{}", **b); }
