//# potential_utf = "0.1"
use potential_utf::{PotentialUtf16, PotentialUtf8};
fn main() {
    let a = PotentialUtf8::from_bytes(b"abc\xff");
    println!("{:?} {}", a.try_as_str().is_err(), a.len());
    println!("{:?} {}", a.to_string_lossy_(), PotentialUtf8::from_str("ok").try_as_str().unwrap());
    println!("{:?}", PotentialUtf16::from_slice(&[104, 105]).chars().collect::<String>());
}
trait L { fn to_string_lossy_(&self) -> String; }
impl L for PotentialUtf8 { fn to_string_lossy_(&self) -> String { String::from_utf8_lossy(&self.0).into_owned() } }
