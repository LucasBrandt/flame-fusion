// Where a clamp with its bounds the wrong way around panics.
use std::cmp::Ordering;
use std::panic::catch_unwind;
#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
struct V(i32);
#[derive(PartialEq, Eq, Debug)]
struct W(i32);
impl PartialOrd for W {
    fn partial_cmp(&self, o: &W) -> Option<Ordering> {
        self.0.partial_cmp(&o.0)
    }
}
impl Ord for W {
    fn cmp(&self, o: &W) -> Ordering {
        print!("c ");
        self.0.cmp(&o.0)
    }
}
fn main() {
    let _ = catch_unwind(|| V(1).clamp(V(3), V(2)));
    let _ = catch_unwind(|| W(1).clamp(W(3), W(2)));
    let _ = catch_unwind(|| (&V(1)).clamp(&V(3), &V(2)));
    let _ = catch_unwind(|| 1.clamp(3, 2));
    let _ = catch_unwind(|| "a".clamp("c", "b"));
    let _ = catch_unwind(|| Some(1).clamp(Some(3), Some(2)));
    let _ = catch_unwind(|| 1.0f64.clamp(3.0, 2.0));
}
