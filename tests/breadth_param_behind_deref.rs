struct S(u8);
impl S { fn len(&self) -> i32 { 1 } fn name(&self) -> &str { "own" } }
trait Tr { fn len(&self) -> Result<i32, ()>; fn name(&self) -> String { "tr".into() } }
impl Tr for S { fn len(&self) -> Result<i32, ()> { Ok(2) } }
fn f<T: Tr>(x: &T) -> Result<i32, ()> { let _n: String = x.name(); Ok(x.len()? + 1) }
struct W<T> { a: Option<T>, b: Vec<T> }
fn g<T: Tr>(w: &W<T>) -> Result<i32, ()> { if let Some(ref a) = w.a { return Ok(a.len()? + w.b[0].len()?); } Ok(0) }
struct U<'a, T>(&'a W<T>);
impl<'a, T> std::ops::Deref for U<'a, T> { type Target = W<T>; fn deref(&self) -> &W<T> { self.0 } }
fn h<T: Tr>(w: U<T>) -> Result<i32, ()> { if let Some(ref a) = w.a { return Ok(a.len()?); } Ok(0) }
fn main() { println!("{:?}", f(&S(1))); let w = W { a: Some(S(1)), b: vec![S(2)] }; println!("{:?} {:?}", g(&w), h(U(&w))); }
