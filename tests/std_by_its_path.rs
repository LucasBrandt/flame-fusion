// fmt::Error and the variants of the prelude, by whichever path they are named.
mod a {
    use std::{vec, prelude::v1::{Default, None, Option, Some, String, ToString, Ok, Err, Vec}};
    pub fn f() -> Option<u32> { let x: Option<u32> = Default::default(); assert_eq!(Some(&x), Some(&None)); None }
    pub fn g(x: Option<u8>) -> Result<Vec<u8>, String> {
        match x { None => Err("n".to_string()), Some(3) => Ok(vec![]), Some(n) => Ok(vec![n]) }
    }
}
mod b {
    use std::fmt::*;
    pub struct B;
    impl Display for B { fn fmt(&self, _: &mut Formatter) -> Result { Err(Error::default()) } }
    pub fn e() -> Error { let e = Error::default(); e.clone() }
}
mod c {
    use std::*;
    pub fn e() -> fmt::Error { fmt::Error::default() }
}
mod d {
    pub fn e() -> Result<(), core::fmt::Error> { Err(core::fmt::Error::default()) }
    pub fn n() -> core::option::Option<u8> { core::prelude::rust_2021::None }
}
fn main() {
    println!("{:?} {:?} {:?} {:?}", a::f(), a::g(None), a::g(Some(3)), a::g(Some(4)));
    use std::fmt::Write;
    let mut s = String::new();
    println!("{:?} {:?}", write!(s, "{}", b::B), s);
    println!("{} {} {:?} {:?} {}", b::e(), c::e(), d::e(), d::n(), c::e() == std::fmt::Error);
    println!("{:?}", <std::fmt::Error as Default>::default());
    let once = std::sync::Once::new();
    once.call_once(|| println!("once"));
    println!("{}", once.is_completed());
}
