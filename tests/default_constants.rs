// Constants that a trait with parameters of its own gives by default.
mod q9 {
trait T<const N: u8> { const X: u8 = N + 1; fn f(&self) -> u8 { Self::X * 2 } } struct S; impl T<4> for S {} struct S3; impl T<5> for S3 { const X: u8 = 50; }
pub fn main() { println!("{} {}", <S as T<4>>::X, S.f()); println!("{} {}", <S3 as T<5>>::X, S3.f()); }
}

mod q10 {
trait D<X: Default + std::fmt::Debug> { const S: usize = std::mem::size_of::<X>(); fn d(&self) -> String { format!("{:?}{}", X::default(), Self::S) } } struct A; impl D<u16> for A {} struct B; impl D<String> for B { const S: usize = 1; }
trait P { const N: usize; const DBL: usize = Self::N * 2; const ARR: [u8; 2] = [Self::N as u8; 2]; } impl P for A { const N: usize = 3; } impl P for B { const N: usize = 4; const DBL: usize = 1; } impl<X: P> P for Vec<X> { const N: usize = X::DBL + 1; } struct Q<X>(X); impl<X: P> Q<X> { const K: usize = <Vec<X> as P>::DBL; fn k(&self) -> [usize; 2] { [Self::K, X::N] } }
pub fn main() { println!("{} {}", A.d(), B.d()); println!("{} {} {:?} {}", A::DBL, B::DBL, A::ARR, <Vec<Vec<A>>>::DBL); println!("{:?} {:?}", Q(A).k(), Q(B).k()); }
}

fn main() {
    q9::main();
    q10::main();
}
