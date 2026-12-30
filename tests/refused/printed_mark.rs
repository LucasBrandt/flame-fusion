// refused: is nothing but what is in it here, so `{:?}` cannot show it
use std::panic::AssertUnwindSafe;

fn main() {
    println!("{:?}", Some(AssertUnwindSafe(1)));
}
