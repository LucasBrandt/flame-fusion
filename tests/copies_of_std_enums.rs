// Of the enums of std's that are Copy, what somebody does with one copy is nothing to the others.
use std::{cmp::Ordering, ops::{Bound, ControlFlow}, task::Poll};
struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let v: Option<Result<i32, i32>> = Some(Err(38)); if let Some(x @ Err(_)) = v { drop(x); } println!("{v:?}");
    let v: Result<i32, u8> = Ok(1); let w = v; drop(w); println!("{v:?}"); let x @ Ok(_) = v else { return }; drop(x); println!("{v:?}");
    let v = Some(Some(3)); if let x @ Some(_) = v { drop(x); } println!("{v:?}");
    let v = Poll::Ready(4); if let x @ Poll::Ready(_) = v { drop(x); } println!("{v:?}");
    let v = Bound::Included(5); if let x @ Bound::Included(_) = v { drop(x); } println!("{v:?}");
    let v = ControlFlow::<i32, i32>::Break(6); if let x @ ControlFlow::Break(_) = v { drop(x); } println!("{v:?}");
    let v = (Ok::<i32, ()>(7), 1); if let (x @ Ok(_), _) = v { drop(x); } println!("{v:?}");
    let v = [Ok::<i32, ()>(8); 2]; for x in v { drop(x); } println!("{v:?}"); let v = std::cmp::Reverse(9); if let x @ std::cmp::Reverse(_) = v { drop(x); } println!("{v:?}");
}
