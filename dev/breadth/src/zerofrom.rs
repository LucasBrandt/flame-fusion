//# zerofrom = { version = "0.1", features = ["derive"] }
use std::borrow::Cow;
use zerofrom::ZeroFrom;
#[derive(ZeroFrom, Debug)]
struct Foo<'a> { name: Cow<'a, str>, n: u32 }
fn main() {
    let owned = Foo { name: Cow::Owned("hi".to_string()), n: 3 };
    let b = Foo::zero_from(&owned);
    println!("{b:?} {}", matches!(b.name, Cow::Borrowed(_)));
    println!("{:?}", <&str>::zero_from(&"x".to_string()));
}
