//# crypto-common = "0.2"
use crypto_common::{array::Array, typenum::{U16, U8}, InvalidLength, Key, KeyInit, KeySizeUser};
struct Cipher([u8; 16]);
impl KeySizeUser for Cipher {
    type KeySize = U16;
}
impl KeyInit for Cipher {
    fn new(key: &Key<Self>) -> Self {
        Cipher((*key).into())
    }
}
fn main() {
    println!("{}", Cipher::key_size());
    println!("{:?}", Cipher::new_from_slice(&[7; 16]).map(|c| c.0));
    println!("{:?}", Cipher::new_from_slice(&[7; 3]).map(|c| c.0) == Err(InvalidLength));
    let a: Array<u8, U8> = Array::from_fn(|i| i as u8);
    println!("{a:?} {InvalidLength}");
}
