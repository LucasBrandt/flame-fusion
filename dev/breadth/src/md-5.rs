//# md-5 = "0.11"
use md5::{Digest, Md5};
fn main() {
    let mut h = Md5::new();
    h.update(b"hello world");
    println!("{:02x?}", h.finalize());
    println!("{:02x?}", Md5::digest([7u8; 130]));
}
