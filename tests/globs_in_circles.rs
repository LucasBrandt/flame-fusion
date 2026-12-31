// Modules that all have globs for each other: a name is looked for once in each, and not on every way through them.
#![allow(unused)]
mod m0 {
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f0(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 0 } }
    pub struct S0(pub u8);
}
mod m1 {
    pub use super::m0::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f1(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 1 } }
    pub struct S1(pub u8);
}
mod m2 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f2(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 2 } }
    pub struct S2(pub u8);
}
mod m3 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f3(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 3 } }
    pub struct S3(pub u8);
}
mod m4 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f4(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 4 } }
    pub struct S4(pub u8);
}
mod m5 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f5(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 5 } }
    pub struct S5(pub u8);
}
mod m6 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f6(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 6 } }
    pub struct S6(pub u8);
}
mod m7 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f7(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 7 } }
    pub struct S7(pub u8);
}
mod m8 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f8(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 8 } }
    pub struct S8(pub u8);
}
mod m9 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f9(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 9 } }
    pub struct S9(pub u8);
}
mod m10 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f10(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 10 } }
    pub struct S10(pub u8);
}
mod m11 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m12::*;
    pub use super::m13::*;
    pub fn f11(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 11 } }
    pub struct S11(pub u8);
}
mod m12 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m13::*;
    pub fn f12(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 12 } }
    pub struct S12(pub u8);
}
mod m13 {
    pub use super::m0::*;
    pub use super::m1::*;
    pub use super::m2::*;
    pub use super::m3::*;
    pub use super::m4::*;
    pub use super::m5::*;
    pub use super::m6::*;
    pub use super::m7::*;
    pub use super::m8::*;
    pub use super::m9::*;
    pub use super::m10::*;
    pub use super::m11::*;
    pub use super::m12::*;
    pub fn f13(x: Option<u8>) -> u8 { match x { Some(other) => other, none => 13 } }
    pub struct S13(pub u8);
}
fn main() {
    use m0::*;
    println!("{} {} {}", f3(None), f13(Some(7)), S9(3).0);
}
