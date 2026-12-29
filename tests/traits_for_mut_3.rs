trait Get { fn get(&mut self) -> u32; fn peek(&self) -> u32; } impl Get for u8 { fn get(&mut self) -> u32 { *self += 1; *self as u32 } fn peek(&self) -> u32 { *self as u32 } }
fn f<T: Get>(t: &mut T) -> u32 { t.get() } fn p<T: Get>(t: &T) -> u32 { t.peek() }
impl<T: Get> Get for &mut T { fn get(&mut self) -> u32 { f::<T>(self) + 100 } fn peek(&self) -> u32 { p::<T>(self) + T::peek(self) } }
fn main() { let mut x = 1u8; println!("{}", (&mut &mut x).get()); let r = &mut x; println!("{}", (&r).peek()); }
