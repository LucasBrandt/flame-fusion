trait Tr<X> { const K: i32 = 50; const N: &'static str; fn go(&self, x: X) -> i32; }
struct A; struct W<T>(T);
impl Tr<i32> for A { const K: i32 = 1; const N: &'static str = "a1"; fn go(&self, x: i32) -> i32 { x } }
impl Tr<u8> for A { const N: &'static str = "a2"; fn go(&self, x: u8) -> i32 { x as i32 } }
impl<T> Tr<W<T>> for A { const K: i32 = 3; const N: &'static str = "a3"; fn go(&self, x: W<T>) -> i32 { 3 } }
trait Up<X>: Tr<X> { const UP: i32 = Self::K + 7; const UN: &'static str = Self::N; const L: usize = Self::N.len() + Self::K as usize; fn up(&self, x: X) -> String { format!("{} {} {} {}", Self::K, Self::UP, Self::N, self.go(x)) } fn arr() -> [i32; 2] { [Self::UP; 2] } }
impl<T: Tr<X>, X> Up<X> for T {}
trait Up2<X, Y>: Up<X> + Up<Y> { const S: i32 = <Self as Up<X>>::UP * 100 + <Self as Up<Y>>::UP; }
impl<T: Up<X> + Up<Y>, X, Y> Up2<X, Y> for T {}
struct Z<T, X>(T, X); impl<T: Tr<X>, X> Z<T, X> { const Q: i32 = T::K * 2; const QN: &'static str = <T as Tr<X>>::N; fn q() -> i32 { Self::Q + T::K } }
fn main() {
    println!("{} {} {}", <A as Up<i32>>::UP, <A as Up<u8>>::UP, <A as Up<W<i32>>>::UP);
    println!("{} {} {}", <A as Up<i32>>::UN, <A as Up<u8>>::UN, <A as Up<W<i32>>>::UN);
    println!("{} {} {}", <A as Up<i32>>::L, <A as Up<u8>>::L, <A as Up<W<i32>>>::L);
    println!("{} | {} | {}", A.up(5i32), A.up(6u8), A.up(W("x")));
    println!("{:?} {:?}", <A as Up<i32>>::arr(), <A as Up<u8>>::arr());
    println!("{} {}", <A as Up2<i32, u8>>::S, <A as Up2<W<u8>, i32>>::S);
    println!("{} {} {} {}", Z::<A, i32>::Q, Z::<A, u8>::Q, Z::<A, u8>::QN, Z::<A, i32>::QN);
    println!("{} {}", Z::<A, i32>::q(), Z::<A, u8>::q());
}
