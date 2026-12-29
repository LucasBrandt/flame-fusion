//# zeroize = { version = "1", features = ["derive"] }
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};
#[derive(Zeroize, ZeroizeOnDrop, Debug)]
struct Key { bytes: [u8; 4], name: String, #[zeroize(skip)] id: u32 }
fn main() {
    let mut secret = b"Air shield password: 1,2,3,4,5".to_vec();
    secret.zeroize();
    println!("{secret:?}");
    let mut k = Key { bytes: [1; 4], name: "n".into(), id: 7 };
    k.zeroize();
    println!("{k:?}");
    let mut z = Zeroizing::new([3u16; 3]);
    z[0] = 4;
    println!("{:?}", *z);
}
