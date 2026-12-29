// Constants whose type is an associated one.
trait F { type Int; const M: Self::Int; const D: Self::Int; }
struct A; impl F for A { type Int = u64; const M: Self::Int = 0x000a_aaaa_aaaa_aaaa; const D: <Self as F>::Int = 1 << 40; }
struct B; impl F for B { type Int = u8; const M: Self::Int = 200; const D: <B as F>::Int = 255; }
fn g<T: F>() -> T::Int { T::M }
fn main() { println!("{} {} {} {} {} {}", A::M, A::D, B::M, B::D, g::<A>(), g::<B>()); println!("{}", B::M.wrapping_add(100)); }
