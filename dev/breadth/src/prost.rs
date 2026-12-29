//# prost = "0.14"
use prost::Message;
#[derive(Clone, PartialEq, Message)]
struct Person {
    #[prost(string, tag = "1")] name: String,
    #[prost(int32, tag = "2")] id: i32,
    #[prost(message, repeated, tag = "4")] phones: Vec<Phone>,
    #[prost(enumeration = "Kind", tag = "5")] kind: i32,
}
#[derive(Clone, PartialEq, Message)]
struct Phone { #[prost(string, optional, tag = "1")] number: Option<String>, #[prost(sint64, tag = "2")] n: i64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, prost::Enumeration)]
#[repr(i32)]
enum Kind { Mobile = 0, Home = 1 }
fn main() {
    let p = Person { name: "Ann".into(), id: -3, phones: vec![Phone { number: Some("555".into()), n: -7 }], kind: Kind::Home as i32 };
    let b = p.encode_to_vec();
    println!("{} {b:?}", p.encoded_len());
    let q = Person::decode(&b[..]).unwrap();
    println!("{q:?} {} {:?}", q == p, q.kind());
    println!("{}", Person::decode(&b[..4]).unwrap_err());
}
