// Constant parameters of all types, casts in types, and whose `ID` it is.
mod c3 {
const A: usize = 300i32 as u8 as usize;
pub fn main() { println!("{}", [0u8; A].len()); }
}

mod c4 {
const fn g(x: usize) -> usize { let y = x as u8; y as usize }
const D: usize = (255u8 as i8 as i32 + 5) as usize;
pub fn main() { println!("{}", [0u8; g(258)].len()); println!("{}", [0u8; D].len()); }
}

mod c7 {
trait Tr { const N: usize; }
struct Bar<const N: usize>; impl<const M: usize> Tr for Bar<M> { const N: usize = M * 2; }
impl<const N: usize> Bar<N> { const LEN: usize = <Bar<N> as Tr>::N; fn l(&self) -> usize { Self::LEN } }
pub fn main() { println!("{}", Bar::<4>.l()); }
}

mod c8 {
fn cg<const N: u8>() -> u8 { N.wrapping_add(200) }
fn ci<const N: i32>() -> i32 { -N / 2 }
fn cc<const C: char>() -> String { format!("{}{:?}", C, C) }
fn cb<const B: bool>() -> bool { !B }
fn c64<const N: u64>() -> u64 { N.rotate_left(8) }
fn ct<const N: u8>() -> &'static str { std::any::type_name_of_val(&N) }
pub fn main() { println!("{} {} {} {}", cg::<100>(), ci::<-7>(), cc::<'x'>(), cb::<true>()); println!("{}", c64::<0xff00000000000001>()); let v = (cg::<3>(), 1); println!("{:?}", v); println!("{}", ct::<3>()); }
}

mod cd {
const fn h(s: u32) -> u32 { let mut x = s; x = x * 7; (x >> 1) as u8 as u32 }
struct T<const N: u32>; impl<const N: u32> T<N> { fn g(&self) -> u32 { N } }
pub fn main() { let t: T<{ h(1000) }> = T; println!("{}", t.g()); let u: T<{ u32::MAX - 1 }> = T; println!("{}", u.g()); }
}

mod p5 {
struct A; struct B;
trait Id { const ID: u32; const NAME: &'static str = "none"; fn id(&self) -> u32 { Self::ID } }
impl Id for A { const ID: u32 = 1; } impl Id for B { const ID: u32 = 2; const NAME: &'static str = "b"; }
impl A { const ID: u32 = 10; }
trait Other { const ID: u32; } impl Other for A { const ID: u32 = 20; }
struct W<T>(T); impl<T: Id> Id for W<T> { const ID: u32 = T::ID * 100; const NAME: &'static str = T::NAME; }
struct Gen<T>(T); impl<T> Gen<T> { const SZ: usize = std::mem::size_of::<T>(); const E: Option<T> = None; }
fn g<T: Id>() -> u32 { T::ID + <T as Id>::ID }
fn h<T: Id + Other>() -> (u32, u32) { (<T as Id>::ID, <T as Other>::ID) }
const MAX: u8 = 7; const PI: i32 = 3; const EPSILON: i32 = 4; const UNIX_EPOCH: i32 = 5;
mod m { pub const MAX: u32 = 99; pub mod n { pub const MAX: u32 = super::MAX + 1; } pub const fn f() -> u32 { n::MAX } }
enum C { X = 3, Y, Z = -5, W } const K: isize = 4;  enum D { P = K, Q }
static mut CNT: u32 = 0; 
pub fn main() {
    println!("{} {} {} {}", A::ID, <A as Id>::ID, <A as Other>::ID, A.id());
    println!("{} {} {} {}", W::<A>::ID, W::<W<B>>::ID, W::<W<B>>::NAME, W::<A>::NAME);
    println!("{} {:?}", g::<A>(), h::<A>());
    println!("{} {} {:?}", Gen::<u16>::SZ, Gen::<u64>::SZ, Gen::<String>::E);
    println!("{} {} {} {}", u8::MAX, MAX, std::u32::MAX, m::n::MAX + m::f());
    println!("{} {} {} {:?}", std::f64::consts::PI, PI, f32::EPSILON, std::time::SystemTime::UNIX_EPOCH == std::time::UNIX_EPOCH);
    println!("{} {} {} {} {} {}", C::X as i32, C::Y as i32, C::Z as i32, C::W as i8, D::P as u8, D::Q as u8);
    println!("{} {:?}", std::time::Duration::MAX.as_secs(), std::time::Duration::ZERO);
    unsafe { CNT += 1; println!("{}", CNT); }
}
}

fn main() {
    c3::main();
    c4::main();
    c7::main();
    c8::main();
    cd::main();
    p5::main();
}
