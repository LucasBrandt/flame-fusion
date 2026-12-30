trait Tr { type T; fn make() -> Self::T; }
#[derive(Debug, PartialEq, Clone, Copy)] enum Enum { Tuple(u8), Unit, Rec { a: u8 } }
#[derive(Debug)] struct St { x: u8 }
#[derive(Debug)] struct Tup(u8);
struct A;
impl Tr for A { type T = Enum; fn make() -> Enum { <A as Tr>::T::Unit } }
struct B; impl Tr for B { type T = St; fn make() -> <B as Tr>::T { St { x: 4 } } }
struct G; impl Tr for G { type T = Gen<u8>; fn make() -> Self::T { <G as Tr>::T::One(1) } }
#[derive(Debug)] enum Gen<T> { One(T), Zero }
type Al = Enum;
impl Enum { const C: u8 = 9; fn new() -> Self { <Self>::Tuple(3) } }
fn f(e: Enum) -> u8 { match e { Enum::Tuple(x) => x, <A as Tr>::T::Unit => 0, Al::Rec { a } => a } }
fn main() {more();
    println!("{:?}", <A as Tr>::T::Tuple(1));
    println!("{:?}", <A as Tr>::T::Unit);
    println!("{:?}", Al::Rec { a: 2 });
    println!("{:?}", <Enum>::Tuple(5)); println!("{:?}", <Al>::Unit); println!("{:?}", Al::Tuple(6));
    println!("{:?} {:?} {:?}", A::make(), B::make(), G::make());
    println!("{:?} {}", <A as Tr>::T::new(), <A as Tr>::T::C);
    println!("{} {} {}", f(Enum::Tuple(7)), f(Enum::Unit), f(Enum::Rec { a: 8 }));
    let v: Vec<Enum> = [1, 2].into_iter().map(<A as Tr>::T::Tuple).collect(); println!("{v:?}");
    let z: Gen<u8> = <G as Tr>::T::Zero; println!("{z:?}");
}
trait Tr2 { type T: std::fmt::Debug; const K: u8 = 3; fn go(&self) -> Self::T; }
impl Tr2 for Al { type T = Gen<Enum>; fn go(&self) -> Self::T { if let Enum::Unit = self { <Self as Tr2>::T::Zero } else { <Self as Tr2>::T::One(*self) } } }
fn genr<S: Tr2<T = Gen<Enum>>>(s: S) -> S::T { if S::K == 3 { s.go() } else { <S as Tr2>::T::One(Enum::Unit) } }
pub fn more() { println!("{:?} {:?} {:?}", Enum::Unit.go(), genr(Enum::Tuple(1)), <Gen<u8> as Zz>::T::Zero); }
trait Zz { type T; } impl<A> Zz for A { type T = A; }
