// Two traits with an associated type of one name, one of them for everything that has the other.
use std::fmt::Debug;
trait DecodeValue: Sized { type Error: Debug; fn decode_value(b: &[u8]) -> Result<Self, Self::Error>; }
trait Decode: Sized { type Error: Debug; fn decode(b: &[u8]) -> Result<Self, Self::Error>; }
impl<T: DecodeValue> Decode for T {
    type Error = <T as DecodeValue>::Error;
    fn decode(b: &[u8]) -> Result<Self, Self::Error> { T::decode_value(b.get(1..).unwrap_or(&[])) }
}
impl DecodeValue for u8 { type Error = String; fn decode_value(b: &[u8]) -> Result<u8, String> { b.first().copied().ok_or("short".to_string()) } }
impl<T: DecodeValue> DecodeValue for Box<T> { type Error = T::Error; fn decode_value(b: &[u8]) -> Result<Self, T::Error> { Ok(Box::new(T::decode_value(b)?)) } }
impl<T: DecodeValue> DecodeValue for std::sync::Arc<T> { type Error = <T as DecodeValue>::Error; fn decode_value(b: &[u8]) -> Result<Self, Self::Error> { T::decode_value(b).map(std::sync::Arc::new) } }
// What is promised of an associated type can go round in circles.
trait Int: Copy { type Signed: Int<Unsigned = Self::Unsigned, Signed = Self::Signed>; type Unsigned: Int<Signed = Self::Signed, Unsigned = Self::Unsigned>; const BITS: u32; fn signed(self) -> Self::Signed; fn unsigned(self) -> Self::Unsigned; }
impl Int for i32 { type Signed = i32; type Unsigned = u32; const BITS: u32 = 32; fn signed(self) -> i32 { self } fn unsigned(self) -> u32 { self as u32 } }
impl Int for u32 { type Signed = i32; type Unsigned = u32; const BITS: u32 = 32; fn signed(self) -> i32 { self as i32 } fn unsigned(self) -> u32 { self } }
trait Float: Copy { type Bits: Int<Signed = Self::Exp, Unsigned = Self::Bits>; type Exp: Int<Unsigned = Self::Bits, Signed = Self::Exp>; fn bits(self) -> Self::Bits; }
impl Float for f32 { type Bits = u32; type Exp = i32; fn bits(self) -> u32 { self.to_bits() } }
fn there_and_back<F: Float>(f: F) -> (F::Exp, F::Bits, u32) { let e = f.bits().signed(); (e, e.unsigned().signed().unsigned(), <F::Bits as Int>::BITS) }
fn main() {
    println!("{:?} {:?}", u8::decode(&[1, 2]), <Box<u8>>::decode(&[1]));
    println!("{:?} {:?}", <Box<Box<u8>> as Decode>::decode(&[0, 7]), <std::sync::Arc<u8> as DecodeValue>::decode_value(&[]));
    println!("{:?}", there_and_back(-1.5f32));
}
