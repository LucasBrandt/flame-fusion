//# subtle = "2"
use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater, CtOption};
fn main() {
    println!("{:?} {}", 5u32.ct_eq(&5), bool::from([1u8, 2].ct_eq(&[1, 3])));
    println!("{}", u8::conditional_select(&1, &2, Choice::from(1)));
    let (mut a, mut b) = (1i64, 2i64);
    i64::conditional_swap(&mut a, &mut b, 1.into());
    println!("{a} {b} {:?}", 9u16.ct_gt(&3).unwrap_u8());
    let o = CtOption::new(4, Choice::from(1)).map(|x: i32| x + 1);
    println!("{:?} {}", Option::<i32>::from(o), CtOption::new(3, 0.into()).unwrap_or(8));
    println!("{:?}", !(Choice::from(1) & Choice::from(0)));
}
