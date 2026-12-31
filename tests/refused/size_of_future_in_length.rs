// refused: the size of a future depends on internals of rustc that Flame Fusion does not model
use std::mem::size_of;

struct Buf {
    bytes: [u8; size_of_result(later)],
}

const fn size_of_result<R>(_: fn() -> R) -> usize {
    size_of::<R>()
}

async fn later() -> u8 {
    1
}

fn main() {
    println!("{}", size_of::<Buf>());
}
