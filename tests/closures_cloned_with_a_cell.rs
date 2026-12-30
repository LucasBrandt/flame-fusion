// A closure that owns a Cell and nothing else that changes: its clone has another one.
use std::cell::Cell;
fn main() {
    let n = Cell::new(1);
    let f = move || { n.set(n.get() + 1); n.get() };
    let g = f.clone();
    println!("{} {} {}", f(), f(), g());
}
