//# tinystr = "0.8"
use tinystr::{tinystr, TinyAsciiStr};
fn main() {
    let s1: TinyAsciiStr<4> = "tEsT".parse().unwrap();
    println!("{s1} {:?} {} {}", s1, s1.to_ascii_lowercase(), s1.to_ascii_titlecase());
    println!("{} {}", s1.is_ascii_alphabetic(), s1 > tinystr!(4, "tE"));
    println!("{:?} {}", TinyAsciiStr::<2>::try_from_str("abc"), tinystr!(8, "ab1").len());
}
