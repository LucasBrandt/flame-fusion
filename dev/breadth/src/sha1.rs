//# sha1 = "0.11"
use sha1::{Digest, Sha1};
fn main() {
    let mut hasher = Sha1::new();
    hasher.update(b"hello world");
    println!("{:02x?}", hasher.finalize_reset());
    println!("{:02x?}", hasher.finalize());
    println!("{:02x?}", &Sha1::digest(vec![b'a'; 200])[..6]);
}
