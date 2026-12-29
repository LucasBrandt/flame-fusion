macro_rules! te { ($v:vis trait $t:ident => $e:ident { $(fn $f:ident(&self $(, $p:ident: $ty:ty $(,)?)*) $(-> $r:ty)?;)* }) => { $v trait $t { $(fn $f(&self $(, $p: $ty)*) $(-> $r)?;)* } $v struct $e; impl $e { fn names() -> Vec<(&'static str, Vec<&'static str>)> { vec![$((stringify!($f), vec![$(stringify!($p)),*])),*] } } } }
te! { pub trait Ob => Dy { fn repr(&self) -> i32; fn get(&self, key: &str) -> Option<i32>; fn call(
 &self, state: &[i32], m: &str, args: &[u8]
 ) -> Result<i32, String>; fn tail(&self, a: i32,); } }
macro_rules! li { ($($x:expr),* $(,)?) => { [$($x),*].len() }; } macro_rules! kv { ($($k:ident = $v:expr $(, ; $n:literal)?),*) => { vec![$((stringify!($k), $v, 0 $(+ $n)?)),*] } }
struct Z; impl Ob for Z { fn repr(&self) -> i32 { 1 } fn get(&self, k: &str) -> Option<i32> { Some(k.len() as i32) } fn call(&self, s: &[i32], m: &str, a: &[u8]) -> Result<i32, String> { Ok((s.len() + m.len() + a.len()) as i32) } fn tail(&self, a: i32) { println!("{a}"); } }
fn main() { println!("{:?}", Dy::names()); println!("{} {:?} {:?}", Z.repr(), Z.get("ab"), Z.call(&[1], "xy", &[1, 2, 3])); Z.tail(4); println!("{} {}", li!(1, 2, 3,), li!(1)); println!("{:?}", kv!(a = 1, ; 5, b = 2)); }
