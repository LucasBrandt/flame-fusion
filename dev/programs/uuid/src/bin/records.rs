//! Names records by uuid, in all the ways a uuid can be written.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::{uuid, Builder, Uuid, Variant};

const HOME: Uuid = uuid!("6ba7b810-9dad-11d1-80b4-00c04fd430c8");

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Record {
    id: Uuid,
    name: String,
}

fn main() {
    let a = Uuid::new_v5(&Uuid::NAMESPACE_URL, b"https://example.com/a");
    let b = Uuid::new_v5(&HOME, "b".as_bytes());
    println!("{a} {b}");
    println!("{} {} {}", a.simple(), a.braced(), a.urn());
    println!("{:X} {:?}", b.hyphenated(), b);
    println!("{} {:?} {:?}", a.get_version_num(), a.get_version(), a.get_variant() == Variant::RFC4122);
    let r = Record { id: a, name: "first".into() };
    let text = serde_json::to_string(&r).unwrap();
    println!("{text}");
    println!("{}", serde_json::from_str::<Record>(&text).unwrap() == r);
    for s in ["6ba7b8109dad11d180b400c04fd430c8", "{6BA7B810-9DAD-11D1-80B4-00C04FD430C8}", "urn:uuid:6ba7b810-9dad-11d1-80b4-00c04fd430c8"] {
        println!("{}", Uuid::parse_str(s).unwrap() == HOME);
    }
    for s in ["", "6ba7b810", "6ba7b810-9dad-11d1-80b4-00c04fd430cg", "6ba7b810-9dad-11d1-80b400c04fd430c8"] {
        println!("{s:?}: {}", s.parse::<Uuid>().unwrap_err());
    }
    let random = Uuid::new_v4();
    println!("{} {} {}", random.get_version_num(), random.is_nil(), random != Uuid::new_v4());
    let fixed = Builder::from_random_bytes([7; 16]).into_uuid();
    println!("{fixed} {:?}", fixed.as_u128());
    println!("{:?}", fixed.as_fields());
    let mut names = HashMap::new();
    names.insert(a, "a");
    names.insert(b, "b");
    println!("{:?} {:?}", names.get(&a), names.get(&Uuid::nil()));
    println!("{}", Uuid::max());
}
