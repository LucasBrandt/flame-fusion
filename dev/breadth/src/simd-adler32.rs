//# simd-adler32 = "0.3"
use simd_adler32::{adler32, Adler32};
fn main() {
    println!("{:x} {:x}", adler32(b"Wikipedia"), adler32(&&vec![7u8; 10000][..]));
    let mut a = Adler32::new();
    a.write(b"rust ");
    a.write(b"is pretty cool, man");
    println!("{:08x}", a.finish());
}
