struct R { n: Vec<i32> } struct A { n: std::sync::Arc<R> }
macro_rules! poe { ($e:expr) => { match $e { Ok(x) => x, Err(e) => panic!("{e}") } } }
macro_rules! tap { ( $s:ident, mut $i:ident => { $($stmt:stmt)* } ) => { #[allow(redundant_semicolons)] { let mut $i = $s.into_inner(); $($stmt)*; A { n: std::sync::Arc::new($i) } } }; }
impl A { fn into_inner(self) -> R { std::sync::Arc::try_unwrap(self.n).ok().unwrap() } fn add(self, x: i32) -> A { tap!(self, mut this => { this.n.push(x); }) } fn two(self) -> A { tap!(self, mut this => { let y = 5; this.n.push(y); if y > 3 { this.n.push(0) } poe!(Ok::<(), String>(())); }) } }
macro_rules! count { ($($s:stmt)*) => { [$(stringify!($s)),*] } }
fn main() { println!("{:?}", A { n: std::sync::Arc::new(R { n: vec![] }) }.add(1).two().n.n); println!("{:?}", count!(a(); b)); println!("{:?}", count!(;;)); }
