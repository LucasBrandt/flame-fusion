#[derive(Debug)] struct N(i32); impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } } struct P { c: u32, deep: bool }
macro_rules! ok { ($e:expr) => { match $e { Ok(val) => val, Err(err) => return Err(err) } }; }
impl P { fn sub(&mut self, end: &dyn Fn(i32) -> bool) -> Result<Vec<N>, N> { self.c += 1; if self.c > 2 { return Err(N(-1)); } Ok((0..5).filter(|x| !end(*x)).map(N).collect()) }
 fn body(&mut self, name: Option<&str>) -> Result<Vec<N>, N> { let old = std::mem::replace(&mut self.deep, true); let b = ok!(self.sub(&|t| match t { 1 if name.is_some() => true, 2 | 3 if name.is_none() => true, 4 => true, _ => false })); self.deep = old; println!("body {b:?}"); Ok(b) } }
fn main() { let mut p = P { c: 0, deep: false }; println!("{:?}", p.body(None)); println!("{:?}", p.body(Some("a"))); println!("{:?}", p.body(Some("b"))); println!("{}", p.deep); }
