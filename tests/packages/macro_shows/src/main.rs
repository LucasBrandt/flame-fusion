use pm::*;
macro_rules! via { ($e:expr, $t:ty, $i:ident, $p:pat, $l:literal, $($r:tt)*) => { (show!($e, $t, $i, $p, $l, $($r)*), show!($($r)+*)) } }
#[attr(x = "y", 1 + 2, z(a, b))]
#[allow(dead_code)]
#[derive(Dv, Clone)]
#[dv(skip, name = "q")]
pub struct Thing<'a, T: Clone = i32> where T: 'a { pub a: &'a T, #[dv(x)] b: Vec<Vec<u8>>, r#type: Option<i32>, }
fn main() {
    for p in show!(a + b  *c, x.y() ; "s\n" 'l' 1.5f32 b"b" 'life: loop {} r#fn <T>::x &&! a=>b ..=) { println!("{p}"); }
    for p in rebuilt!(a+b(c , d){e;f}[g] -> h) { println!("{p}"); }
    for p in literals!() { println!("{p}"); }
    for p in built!(alpha beta (g h) "s" +
        gamma 12u8) { println!("{p}"); }
    let (x, y) = via!(1 + 2 * 3, Vec<i32>, name, Some(_), -5, a b+ (c) , "d"); for p in x.iter().chain(y) { println!("{p}"); }
    println!("{}", apart::said());
    println!("{}", derived());
    for p in ATTR.iter().chain(DERIVE) { println!("{p}"); }
}
// A derive that is done is gone, one that is still to come is there.
mod apart {
    use pm::*;
    #[derive(PartialEq)]
    #[repr(C)]
    #[derive(Dv)]
    #[derive(Clone)]
    pub struct Two;
    pub fn said() -> String { DERIVE.join("\n") }
}

// So is `#[derive(..)]`.
#[derive(Debug, Default)]
#[pm::no_derive({})]
struct Braced;
#[derive(Clone, Debug, Default)]
#[pm::no_derive]
#[allow(dead_code)]
struct Same {
    #[allow(unused)]
    a: u8,
}
#[pm::no_derive(();)]
#[allow(dead_code)]
struct Tuple;
fn derived() -> String {
    format!("{:?} {:?}", Braced::default(), Same::default().clone())
}

// `#[test]` is an attribute that is gone once it had its turn, and the others are not.
#[cfg(test)]
mod tests {
    #[test]
    #[pm::sees()]
    fn first() {}

    #[pm::sees(test)]
    #[test]
    fn last() {}

    #[test]
    #[should_panic]
    #[pm::sees(should_panic)]
    fn fails() {
        panic!();
    }

    #[pm::sees(test, should_panic)]
    #[test]
    #[pm::sees(should_panic)]
    #[should_panic]
    fn between() {
        panic!();
    }
}
