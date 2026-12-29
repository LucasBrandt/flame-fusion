#[derive(Clone, Copy)] #[repr(u8)] enum H { Z = 0, A = 67, B = 163 }
#[derive(Clone, Copy)] enum N { M = -1, P = 300 }
struct Pair<A, B> { a: A, b: B } struct T2<A>(A);
enum E<T> { X(T), Y }
fn main() {
    println!("{} {} {}", H::B as i8, H::A as i8, H::Z as u16);
    println!("{} {} {} {}", N::M as u8, N::M as u32, N::P as u8, N::P as i64);
    let Pair::<u8, _> { a, b } = Pair { a: 4, b: 'c' }; println!("{} {b} {}", std::mem::size_of_val(&a), a);
    let T2::<i64>(x) = T2(3); println!("{}", std::mem::size_of_val(&x));
    match E::X(1) { E::X::<u16>(n) => println!("{}", std::mem::size_of_val(&n)), E::Y => {} }
    match E::Y { E::<u8>::X(n) => println!("{n}"), E::<u8>::Y => println!("y") }
    println!("{}", (main as fn() as usize as u8) == (main as fn() as u8));
}
