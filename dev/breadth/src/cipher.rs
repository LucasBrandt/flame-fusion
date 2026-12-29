//# cipher = "0.5"
//# aes = "0.9"
//# ctr = "0.10"
use cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit, KeyIvInit, StreamCipher, StreamCipherSeek};
type Ctr = ctr::Ctr64BE<aes::Aes128>;
fn main() {
    let mut buf = *b"hello world! this is my plaintext.";
    let mut c = Ctr::new(&[0x42; 16].into(), &[0x24; 16].into());
    c.apply_keystream(&mut buf);
    println!("{:02x?}", &buf[..16]);
    c.seek(0u32);
    c.apply_keystream(&mut buf);
    println!("{:?}", std::str::from_utf8(&buf));
    let a = aes::Aes128::new(&[1; 16].into());
    let mut b = [2u8; 16].into();
    a.encrypt_block(&mut b);
    println!("{b:02x?}");
    a.decrypt_block(&mut b);
    println!("{b:02x?}");
}
