//# data-encoding = "2"
use data_encoding::{Specification, BASE32, BASE64, HEXLOWER, HEXUPPER_PERMISSIVE};
fn main() {
    println!("{} {}", BASE64.encode(b"Hello world"), BASE32.encode(b"foobar1"));
    println!("{:?} {:?}", BASE64.decode(b"SGVsbA=="), HEXUPPER_PERMISSIVE.decode(b"aB0"));
    println!("{}", HEXLOWER.decode(b"6x").unwrap_err());
    let mut s = Specification::new();
    s.symbols.push_str("01234567");
    println!("{}", s.encoding().unwrap().encode(b"ab"));
}
