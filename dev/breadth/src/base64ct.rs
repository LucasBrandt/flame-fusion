//# base64ct = { version = "1", features = ["alloc"] }
use base64ct::{Base64, Base64UrlUnpadded, Encoding};
fn main() {
    let e = Base64::encode_string(b"example bytestring!");
    println!("{e} {:?}", Base64::decode_vec(&e).map(|v| v.len()));
    let mut buf = [0u8; 16];
    println!("{:?} {}", Base64UrlUnpadded::encode(&[255, 254, 1], &mut buf), Base64::decode_vec("a?==").unwrap_err());
}
