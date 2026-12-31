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
    format!("{:?} {:?} {}", Braced::default(), Same::default().clone(), changed())
}

// And they go by what the type was before the macro.
#[derive(Debug, PartialEq, Eq, PartialOrd, std::cmp::Ord, Hash)]
#[pm::instead(struct Pair<T, const N: usize> where T: Copy { more: f32, r#type: [T; N], b: Vec<T> })]
struct Pair<T = u8, const N: usize = 2> where T: Copy {
    r#type: [T; N],
    b: Vec<T>,
}
#[derive(Debug, PartialEq, Default)]
#[pm::instead(#[derive(Clone)] struct Round(u32, String);)]
struct Round(#[allow(unused)] pub u32, String);
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[pm::instead(#[allow(dead_code)] enum Unit { Unit, Other(u8) } mod unit { pub(super) use super::Unit::Unit; } use unit::*;)]
struct Unit;
fn changed() -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let hash = |x: &Pair<u8, 2>| {
        let mut h = DefaultHasher::new();
        x.hash(&mut h);
        h.finish()
    };
    let a = Pair { more: 1.5, r#type: [1u8, 2], b: vec![3] };
    let b = Pair { more: 2.5, r#type: [1, 2], b: vec![3] };
    let c = Pair { more: 0.5, r#type: [1, 2], b: vec![4] };
    let round = Round::default();
    format!(
        "{a:?} {} {} {:?} {:?} {} {round:?} {} {:?} {}",
        a == b,
        a == c,
        a.partial_cmp(&c),
        c.cmp(&b),
        hash(&a) == hash(&b),
        round == Round(0, "x".to_string()).clone(),
        Unit::Unit.clone(),
        Unit::Other(1) == Unit::Other(2),
    )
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
