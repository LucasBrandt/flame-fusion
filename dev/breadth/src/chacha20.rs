//# chacha20 = { version = "0.10", features = ["cipher"] }
use chacha20::{cipher::{KeyIvInit, StreamCipher, StreamCipherSeek}, ChaCha20};
fn main() {
    let mut c = ChaCha20::new(&[0x42; 32].into(), &[0x24; 12].into());
    let mut buf = [0u8; 9];
    c.apply_keystream(&mut buf);
    println!("{buf:02x?}");
    c.seek(3u32);
    println!("{:?}", c.try_current_pos::<u64>());
    c.apply_keystream(&mut buf);
    println!("{buf:02x?}");
}
