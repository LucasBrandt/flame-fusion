trait Q {
    fn trim(&self) -> i32;
    fn chars(&self) -> i32;
    fn len(&self) -> i32;
    fn first(&self) -> i32;
    fn concat(&self) -> i32;
    fn as_str(&self) -> i32;
    fn map(&self) -> i32;
    fn as_slice(&self) -> i32;
    fn push(&self) -> i32;
}
macro_rules! im { ($($t:ty)*) => { $(impl Q for $t { fn trim(&self) -> i32 { 1 } fn chars(&self) -> i32 { 2 } fn len(&self) -> i32 { 3 } fn first(&self) -> i32 { 4 } fn concat(&self) -> i32 { 5 } fn as_str(&self) -> i32 { 6 } fn map(&self) -> i32 { 7 } fn as_slice(&self) -> i32 { 8 } fn push(&self) -> i32 { 9 } })* } }
im! { String Vec<u8> [u8; 2] Box<str> Option<u8> }
fn a() {
    let s = "ab".to_string();
    println!("{:?}", String::trim(&s));
    println!("{:?}", String::chars(&s));
    println!("{:?}", String::len(&s));
    println!("{:?}", <String>::as_str(&s));
    println!("{:?}", String::first(&s));
    println!("{:?}", str::trim(&s));
}
fn b() {
    let s = vec![1u8, 2];
    println!("{:?}", Vec::first(&s));
    println!("{:?}", <Vec<u8>>::concat(&s));
    println!("{:?}", <Vec<u8>>::len(&s));
    println!("{:?}", <Vec<u8>>::as_slice(&s));
    println!("{:?}", <[u8]>::first(&s));
    println!("{:?}", <Vec<u8>>::trim(&s));
}
fn c() {
    let s = [1u8, 2];
    println!("{:?}", <[u8; 2]>::first(&s));
    println!("{:?}", <[u8; 2]>::len(&s));
    println!("{:?}", <[u8; 2]>::as_slice(&s));
    println!("{:?}", <[u8; 2]>::map(s, |x| x + 1));
    println!("{:?}", <[u8; 2]>::push(&s));
}
fn d() {
    let s: Box<str> = "ab".into();
    println!("{:?}", <Box<str>>::len(&s));
    println!("{:?}", <Box<str>>::trim(&s));
    println!("{:?}", Option::map(Some(1u8), |x| x + 1));
    println!("{:?}", <Option<u8>>::first(&Some(1u8)));
    println!("{:?}", Option::as_slice(&Some(1u8)));
}
fn main() {
    a();
    b();
    c();
    d();
}
