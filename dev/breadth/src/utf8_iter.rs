//# utf8_iter = "1"
use utf8_iter::Utf8CharsEx;
fn main() {
    let b = b"a\xc3\xa9\xe2\x98\xf0\x9f\x98\x80\xff";
    println!("{:?}", b.chars().collect::<String>());
    println!("{:?}", b.char_indices().rev().collect::<Vec<_>>());
    println!("{:?}", utf8_iter::ErrorReportingUtf8Chars::new(b).filter(|c| c.is_err()).count());
}
