use std::mem::{align_of, size_of, transmute};
extern "C" {
    fn abs(x: i32) -> i32;
    fn pow(a: f64, b: f64) -> f64;
    fn toupper(c: i32) -> i32;
}
#[allow(dead_code)]
struct S {
    a: u8,
    b: u32,
    c: u16,
}
unsafe trait Zero {
    fn zero() -> Self;
}
unsafe impl Zero for i32 {
    fn zero() -> i32 {
        0
    }
}
fn main() {
    unsafe {
        println!(
            "{} {} {}",
            abs(-5),
            pow(2.0, 10.0),
            toupper('a' as i32) as u8 as char
        );
        println!(
            "{:#x} {} {:?}",
            transmute::<f32, u32>(1.0),
            transmute::<u32, i32>(u32::MAX),
            transmute::<u32, [u8; 4]>(0x01020304)
        );
        let y: f64 = transmute(0x4000000000000000u64);
        println!("{y}");
    }
    println!(
        "{} {} {} {} {}",
        size_of::<S>(),
        size_of::<[u16; 5]>(),
        align_of::<u64>(),
        size_of::<(u8, u64)>(),
        size_of::<&str>()
    );
    println!("{}", <i32 as Zero>::zero());
}
