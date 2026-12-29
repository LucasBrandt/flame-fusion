//# der = { version = "0.8", features = ["alloc", "derive", "oid"] }
use der::{asn1::{ObjectIdentifier, OctetStringRef}, Decode, Encode, Sequence};
#[derive(Debug, PartialEq, Sequence)]
struct Alg<'a> { oid: ObjectIdentifier, params: Option<bool>, data: OctetStringRef2<'a>, n: u32 }
type OctetStringRef2<'a> = &'a OctetStringRef;
fn main() {
    let a = Alg { oid: ObjectIdentifier::new_unwrap("1.2.840"), params: None, data: OctetStringRef::new(&[1, 2]).unwrap(), n: 300 };
    let b = a.to_der().unwrap();
    println!("{b:02x?}");
    println!("{:?}", Alg::from_der(&b).unwrap() == a);
    println!("{}", Alg::from_der(&b[..5]).unwrap_err());
    println!("{:?} {:?}", u8::from_der(&[2, 1, 5]), bool::from_der(&[1, 1, 3]).is_err());
}
