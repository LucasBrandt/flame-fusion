//# bstr = "1"
use bstr::{ByteSlice, ByteVec, B};
fn main() {
    let s = b"foo \xF0\x9F\x92 bar\xffbaz";
    println!("{:?} {}", s.as_bstr(), s.to_str_lossy());
    println!("{:?} {:?}", s.find("bar"), s.words().collect::<Vec<_>>());
    println!("{:?}", B("a,b,,c").split_str(",").map(|b| b.as_bstr()).collect::<Vec<_>>());
    println!("{:?} {:?}", "héé".as_bytes().graphemes().count(), B("  x ").trim());
    let mut v = Vec::from("ab");
    v.push_char('ß');
    println!("{:?} {:?}", v.to_uppercase().as_bstr(), v.replace("a", "zz").char_indices().last());
}
