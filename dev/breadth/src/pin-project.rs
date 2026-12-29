//# pin-project = "1"
use pin_project::{pin_project, pinned_drop};
use std::pin::{pin, Pin};
#[pin_project(PinnedDrop)]
struct Struct<T, U: std::fmt::Debug> { #[pin] pinned: T, unpinned: U }
#[pinned_drop]
impl<T, U: std::fmt::Debug> PinnedDrop for Struct<T, U> {
    fn drop(self: Pin<&mut Self>) { println!("drop {:?}", self.project().unpinned) }
}
#[pin_project(project = EnumProj)]
enum Enum<T> { Tuple(#[pin] T, i32), Unit }
fn main() {
    let mut s = pin!(Struct { pinned: 1, unpinned: "u" });
    let p = s.as_mut().project();
    *p.unpinned = "v";
    println!("{}", p.pinned);
    let mut e = pin!(Enum::Tuple('c', 1));
    if let EnumProj::Tuple(c, n) = e.as_mut().project() { *n += 1; println!("{c} {n}") }
    println!("{}", matches!(pin!(Enum::<u8>::Unit).project(), EnumProj::Unit));
}
