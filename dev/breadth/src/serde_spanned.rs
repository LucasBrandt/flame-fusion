//# serde_spanned = "1"
//# toml = "1"
//# serde = { version = "1", features = ["derive"] }
use serde_spanned::Spanned;
#[derive(serde::Deserialize, Debug)]
struct Value { s: Spanned<String>, n: Spanned<i32> }
fn main() {
    let v: Value = toml::from_str("s = \"value\"\nn = 42\n").unwrap();
    println!("{:?} {:?} {}", v.s.span(), v.s.get_ref(), v.n.into_inner());
    println!("{:?}", Spanned::new(1..2, "x"));
}
