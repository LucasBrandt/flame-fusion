//# deranged = { version = "0.5", features = ["macros"] }
use deranged::{int, opt_int, RangedU8, RangedI32, OptionRangedU8};
fn main() {
    let a = RangedU8::<1, 12>::new(5).unwrap();
    println!("{a} {:?} {:?}", a, RangedU8::<1, 12>::new(13));
    println!("{:?} {}", a.checked_add(8), a.saturating_add(100));
    println!("{} {}", a.get(), RangedI32::<-5, 5>::MIN);
    println!("{:?}", "7".parse::<RangedU8<0, 9>>());
    println!("{:?} {:?}", OptionRangedU8::<0, 3>::None.get(), a.expand::<0, 20>());
    let x = <int!(0, 60)>::new_static::<30>();
    println!("{:?}", <opt_int!(-5, 5)>::None);
    println!("{x:03}");
}
