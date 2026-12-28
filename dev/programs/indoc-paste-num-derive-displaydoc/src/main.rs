use indoc::{formatdoc, indoc}; use num_derive::{FromPrimitive, ToPrimitive}; use num_traits::{FromPrimitive as _, ToPrimitive as _}; use displaydoc::Display;
#[derive(FromPrimitive, ToPrimitive, Debug, PartialEq, Clone, Copy)] enum Level { Low = 1, Mid = 5, High = 9 }
macro_rules! getters { ($($n:ident: $t:ty),*) => { paste::paste! { struct Bag { $($n: $t),* } impl Bag { $(fn [<get_ $n>](&self) -> &$t { &self.$n } fn [<$n:upper _LEN>]() -> usize { stringify!($n).len() })* } } } }
getters!(name: String, size: u32);
#[derive(Display, Debug)] enum Fault { /// cannot open {0}
    Open(String), /// bad value {value:?} at {line}
    Bad { value: u8, line: usize }, /// nothing
    None }
fn main() {
    println!("{:?} {:?} {:?}", Level::from_i32(5), Level::from_u8(2), Level::High.to_u64());
    print!("{}", indoc! {"
        one
          two
        three \"q\"
    "}); let n = 4; println!("{}", formatdoc! {r#"
        n = {n}
            {x:>5}"#, x = n * 2});
    let b = Bag { name: "z".into(), size: 3 }; println!("{} {} {} {}", b.get_name(), b.get_size(), Bag::NAME_LEN(), Bag::SIZE_LEN());
    for f in [Fault::Open("x.txt".into()), Fault::Bad { value: 3, line: 9 }, Fault::None] { println!("{f} / {f:?}"); }
}
