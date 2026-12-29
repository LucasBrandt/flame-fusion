struct S<T, U = u16> { a: T, b: U } trait Tr { type A; } impl Tr for u8 { type A = S<u8, u16>; } fn f<T: Tr<A = S<u8>>>() { let s = T::A { a: 0, b: 1 }; match s { T::A { a, b } => println!("{a} {b}") } }
fn main() { f::<u8>(); }
