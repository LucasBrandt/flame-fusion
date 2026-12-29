//# pkcs8 = { version = "0.11", features = ["alloc"] }
use pkcs8::{der::{Decode, Encode}, AlgorithmIdentifierRef, ObjectIdentifier, PrivateKeyInfoRef};
fn main() {
    let der = [0x30, 0x10, 2, 1, 0, 0x30, 5, 6, 3, 0x2b, 0x65, 0x70, 4, 4, 4, 2, 1, 2];
    let k = PrivateKeyInfoRef::try_from(&der[..]).unwrap();
    println!("{} {:?} {:?}", k.algorithm.oid, k.private_key.as_bytes(), k.version());
    println!("{}", k.to_der().unwrap() == der);
    println!("{}", PrivateKeyInfoRef::from_der(&der[..9]).unwrap_err());
    println!("{:?}", k.algorithm == AlgorithmIdentifierRef { oid: ObjectIdentifier::new_unwrap("1.3.101.112"), parameters: None });
}
