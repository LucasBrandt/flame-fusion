#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq, Ord, Hash)]
enum A {
    X = b'x' as isize,
    Y = -8,
    Z = K as isize + 1,
    W = 243,
    V = if K > 3 { 70 } else { 60 },
    T = -128,
    U = 4,
    S = 90,
}
const K: u8 = 40;
const fn f(n: isize) -> isize {
    let mut i = 0;
    let mut s = 1;
    while i < n {
        s *= 3;
        i += 1;
    }
    s
}
#[repr(u8)]
#[derive(Clone, Copy)]
enum B {
    A = 200,
    B,
    C,
}
#[repr(i16)]
enum C {
    A = -1,
    B(i32) = 5,
    D { x: u8 },
}
#[repr(u64)]
#[derive(Clone, Copy)]
enum Big {
    M = u64::MAX,
    N = 1 << 40,
}
const ARR: [i32; 9] = [K as i32; 9];
static TBL: [u8; B::C as usize - 200] = [1; 2];
static WR: [u8; (259i32 as u8) as usize] = [7; (-253i32) as u8 as usize];
fn main() {
    for a in [A::X, A::Y, A::Z, A::W, A::V, A::U, A::T, A::S] {
        print!("{} {} {} | ", a as i32, a as u8, a as i64 as f32);
    }
    println!();
    println!("{} {} {}", B::B as i8, B::C as u32, B::A as u16);
    println!("{} {} {}", Big::M as u32, Big::N as i64, Big::M as i64);
    println!("{}", A::Y < A::X);
    println!("{:?} {:?}", (ARR, WR), TBL);
    println!("{}", (B::C as u8).wrapping_add(60));
    let v = [A::X, A::T, A::U];
    println!("{:?}", v.iter().max());
    println!("{:?}", v.iter().map(|&a| a as i32).collect::<Vec<_>>());
    let _ = (C::A, C::B(1), C::D { x: 1 });
}
