//# pin-project-lite = "0.2"
use pin_project_lite::pin_project;
use std::pin::{pin, Pin};
pin_project! {
    #[derive(Debug)]
    struct Struct<T, U> {
        #[pin]
        pinned: T,
        unpinned: U,
    }
}
pin_project! {
    #[project = EnumProj]
    enum Enum<T, U> {
        Variant { #[pin] pinned: T, unpinned: U },
        Empty,
    }
}
impl<T, U: std::ops::AddAssign<i32>> Struct<T, U> {
    fn method(self: Pin<&mut Self>) {
        let this = self.project();
        let _: Pin<&mut T> = this.pinned;
        *this.unpinned += 1;
    }
}
fn main() {
    let mut s = pin!(Struct { pinned: "a", unpinned: 1 });
    s.as_mut().method();
    println!("{s:?}");
    let mut e = pin!(Enum::Variant { pinned: 1, unpinned: 2 });
    match e.as_mut().project() {
        EnumProj::Variant { pinned, unpinned } => {
            *unpinned += *pinned;
            println!("{unpinned}");
        }
        EnumProj::Empty => {}
    }
    println!("{}", matches!(pin!(Enum::<i32, i32>::Empty).project(), EnumProj::Empty));
}
