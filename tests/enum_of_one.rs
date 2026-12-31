// The number of an enum's only variant can be made of the enum's size.
use std::mem::size_of;
enum Thing { Variant = size_of::<Thing>() as isize }
fn main() {
    println!("{} {}", Thing::Variant as isize, size_of::<Thing>());
}
