use core::range::RangeToInclusive;
use std::ops::Index;
struct Span(usize, usize);
impl Index<Span> for [u8] { type Output = [u8]; fn index(&self, s: Span) -> &[u8] { &self[s.0..s.1] } }
impl Index<Span> for str { type Output = str; fn index(&self, s: Span) -> &str { &self[s.0..s.1] } }
fn main() { more();
    let arr = [0, 1, 2, 3, 4];
    assert_eq!(arr[RangeToInclusive::from(..=3)], [0, 1, 2, 3]);
    println!("{:?} {}", b"hello"[Span(1, 3)].len(), &"hello"[Span(1, 3)]);
    println!("{}", &"hello"[RangeToInclusive::from(..=3)]);
}
struct Name(&'static str);
impl Index<Name> for [(&'static str, i32)] { type Output = i32; fn index(&self, n: Name) -> &i32 { &self.iter().find(|p| p.0 == n.0).unwrap().1 } }
#[test] fn t() {}
pub fn more() { let v = vec![("a", 1), ("b", 2)]; println!("{} {}", v[Name("b")], [("z", 26)][Name("z")]); let s = String::from("abc"); println!("{}", &s[Span(0, 2)]); }
