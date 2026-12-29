//# form_urlencoded = "1"
use std::borrow::Cow;
fn main() {
    let encoded: String = form_urlencoded::Serializer::new(String::new()).append_pair("foo", "bar & baz").append_pair("saison", "Été+hiver").finish();
    println!("{encoded}");
    let p: Vec<(Cow<str>, Cow<str>)> = form_urlencoded::parse(encoded.as_bytes()).collect();
    println!("{p:?}");
    println!("{}", form_urlencoded::byte_serialize(b"a b\xff").collect::<String>());
}
