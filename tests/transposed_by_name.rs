#[derive(Debug, Clone, PartialEq)] struct Bad;
fn t(x: i32) -> Result<i32, Bad> { if x <= 5 { Ok(x + 1) } else { Err(Bad) } }
fn main() {
    let res: Result<Vec<i32>, Bad> = (0..10).map(|x| { let y = t(x)?; Ok(if y % 2 == 0 { Some(y - 1) } else { None }) }).filter_map(Result::transpose).collect();
    println!("{res:?}");
    let f = |x: i8| -> Result<i32, std::num::TryFromIntError> { Ok(x.try_into()?) };
    println!("{:?}", f(3));
    println!("{}", *std::cell::LazyCell::<String>::new(|| "x".into()));
    let x = std::panic::catch_unwind(|| std::iter::repeat(1).count());
    println!("{}", x.is_err());
    println!("{:?}", std::panic::catch_unwind(|| [1, 2, 3].copy_within(5..6, 0)).is_err());
}
