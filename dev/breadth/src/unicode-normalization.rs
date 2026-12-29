//# unicode-normalization = "0.1"
use unicode_normalization::{char::compose, is_nfc, UnicodeNormalization};
fn main() {
    println!("{:?} {}", compose('A', '\u{30a}'), is_nfc("a\u{308}"));
    let s = "ÅΩ ﬁ 각";
    println!("{:?}", s.nfc().collect::<String>());
    println!("{:?}", s.nfd().collect::<String>());
    println!("{:?} {:?}", s.nfkc().collect::<String>(), s.nfkd().count());
}
