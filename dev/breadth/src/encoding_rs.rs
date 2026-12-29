//# encoding_rs = "0.8"
use encoding_rs::{Encoding, GB18030, SHIFT_JIS, UTF_8, WINDOWS_1252};
fn main() {
    let (s, enc, bad) = SHIFT_JIS.decode(b"\x83\x6E\x83\x8D\x81\x5B");
    println!("{s} {} {bad}", enc.name());
    let (b, _, bad) = WINDOWS_1252.encode("é€木");
    println!("{b:?} {bad}");
    println!("{:?} {:?}", Encoding::for_label(b"latin1").map(|e| e.name()), GB18030.decode_without_bom_handling_and_without_replacement(b"\xff"));
    println!("{:?}", UTF_8.decode(b"\xef\xbb\xbfa\xff"));
}
