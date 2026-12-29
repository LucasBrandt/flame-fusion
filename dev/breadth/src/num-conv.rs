//# num-conv = "0.2"
use num_conv::prelude::*;
fn main() {
    println!("{} {} {}", 5u8.extend::<u32>(), 300u16.truncate::<u8>(), 200u8.cast_signed());
    println!("{} {}", (-1i8).cast_unsigned().widen::<u64>(), (-1i8).extend::<i64>());
}
