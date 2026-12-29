//# hmac = "0.13"
//# sha2 = "0.11"
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
fn main() {
    let mut mac = Hmac::<Sha256>::new_from_slice(b"my secret and secure key").unwrap();
    mac.update(b"input message");
    let code = mac.clone().finalize().into_bytes();
    println!("{:02x?}", code);
    println!("{:?} {}", mac.clone().verify_slice(&code[..]), mac.verify_slice(b"no").unwrap_err());
}
