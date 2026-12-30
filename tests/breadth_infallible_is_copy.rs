use std::convert::Infallible;
trait Inhabited {} impl Inhabited for u8 {}
trait With<T> { fn with<O, F: FnOnce(T) -> O>(self, f: F) -> O; }
impl<T: Inhabited> With<T> for T { fn with<O, F: FnOnce(T) -> O>(self, f: F) -> O { f(self) } }
impl<T> With<T> for Infallible { fn with<O, F: FnOnce(T) -> O>(self, _f: F) -> O { match self {} } }
trait Show { fn show(&self) -> String; }
enum Repr<P, Q> { C, Prim(P), Pack(Q) }
impl<P: With<u8> + Copy, Q: With<u8> + Copy> Show for Repr<P, Q> { fn show(&self) -> String { match self { Repr::C => "C".into(), Repr::Prim(p) => p.with(|x| format!("p{x}")), Repr::Pack(q) => q.with(|x| format!("q{x}")) } } }
fn main() { println!("{} {} {}", Repr::<Infallible, u8>::Pack(3).show(), Repr::<u8, Infallible>::Prim(4).show(), Repr::<Infallible, u8>::C.show()); let r: Result<u8, Infallible> = Ok(1); println!("{:?} {}", r.clone(), size_of::<Infallible>()); }
