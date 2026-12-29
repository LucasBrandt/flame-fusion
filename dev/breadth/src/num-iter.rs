//# num-iter = "0.1"
use num_iter::{range, range_from, range_inclusive, range_step, range_step_inclusive};
fn main() {
    println!("{:?} {}", range(0, 5).collect::<Vec<i32>>(), range(5u8, 1).count());
    println!("{:?} {:?}", range_inclusive(0i8, 3).rev().collect::<Vec<_>>(), range_step(10, 0, -3).collect::<Vec<i64>>());
    println!("{:?} {:?}", range_step_inclusive(250u8, 255, 5).collect::<Vec<_>>(), range_from(7u16).take(2).last());
}
