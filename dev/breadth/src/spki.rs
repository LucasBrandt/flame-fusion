//# spki = { version = "0.8", features = ["alloc"] }
//# der = "0.8"
use der::{Decode, Encode};
use spki::{AlgorithmIdentifierRef, ObjectIdentifier, SubjectPublicKeyInfoRef};
fn main() {
    let der = [0x30, 0x0e, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x05, 0x00, 1, 2, 3, 4];
    let i = SubjectPublicKeyInfoRef::try_from(&der[..]).unwrap();
    println!("{} {:?}", i.algorithm.oid, i.subject_public_key.raw_bytes());
    println!("{}", i.algorithm.assert_algorithm_oid(ObjectIdentifier::new_unwrap("1.2.3")).unwrap_err());
    println!("{:?} {}", i.to_der().map(|d| d == der), AlgorithmIdentifierRef::from_der(&[1]).unwrap_err());
}
