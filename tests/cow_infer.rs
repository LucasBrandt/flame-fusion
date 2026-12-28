use std::borrow::Cow;
struct O<'a> { a: &'a str }
fn f<'a>(o: &O<'a>, n: usize, line: &'a str) -> Cow<'a, str> {
    let mut r = if n == 0 { Cow::Owned(o.a.to_owned()) } else if n == 1 { Cow::Owned(o.a.to_owned()) } else { Cow::from("") };
    r += &line[1..2];
    if n < 2 { r.to_mut().push_str("!"); }
    r
}
fn main() { let o = O { a: "x" }; for n in 0..3 { let r = f(&o, n, "abc"); println!("{} {}", r, matches!(r, Cow::Borrowed(_))); } }
