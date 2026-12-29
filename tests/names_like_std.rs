// Functions of the program's own that are called like associated functions of std.
use std::str::FromStr;

fn from_str<T: FromStr>(s: &str) -> Option<T> {
    std::str::FromStr::from_str(s).ok()
}

fn from_u32(_: u32) -> &'static str {
    "mine"
}

fn new() -> i32 {
    -1
}

fn from_digit(_: u32, _: u32) -> i32 {
    -2
}

fn swap(a: i32, b: i32) -> (i32, i32) {
    (b, a)
}

fn now() -> i32 {
    -3
}

fn default() -> i32 {
    -4
}

fn main() {
    println!("{:?} {:?}", from_str::<i32>("5"), from_str::<u8>("300"));
    println!("{} {}", char::from_str("ab").is_err(), char::from_str("a").is_err());
    println!("{:?} {:?}", i32::from_str("7"), bool::from_str("x").map_err(|e| e.to_string()));
    println!("{:?} {}", char::from_u32(97), from_u32(97));
    println!("{:?} {}", String::new(), new());
    println!("{:?} {}", char::from_digit(7, 10), from_digit(7, 10));
    let (mut a, mut b) = swap(1, 2);
    std::mem::swap(&mut a, &mut b);
    println!("{} {}", a, b);
    println!("{} {}", std::time::Instant::now().elapsed().as_secs() < 100, now());
    println!("{:?} {} {}", String::default(), i32::default(), default());
}
