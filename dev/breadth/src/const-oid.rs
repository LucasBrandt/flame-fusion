//# const-oid = "0.10"
use const_oid::ObjectIdentifier;
const MY_OID: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.1");
fn main() {
    println!("{MY_OID} {:?} {}", MY_OID.as_bytes(), MY_OID.arcs().count());
    println!("{:?} {:?}", MY_OID.parent().map(|p| p.to_string()), MY_OID.push_arc(5).unwrap().arc(7));
    println!("{:?} {}", ObjectIdentifier::new("1.2.x"), ObjectIdentifier::from_bytes(&[42, 3]).unwrap());
}
