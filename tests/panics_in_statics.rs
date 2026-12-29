use std::sync::*;
static P: LazyLock<i32> = LazyLock::new(|| panic!("bad"));
static V: LazyLock<Vec<i32>> = LazyLock::new(|| { let v: Vec<i32> = vec![]; let n = v[std::hint::black_box(3)]; vec![n] });
struct D; impl D { fn f(x: i32) -> i32 { std::panic::Location::caller(); x.checked_add(1).unwrap() } }
static F: fn(i32) -> i32 = |x| D::f(x) / 0i32.min(x);
const G: fn(i32) -> i32 = |x| 100 / x;
thread_local! { static T: i32 = None::<i32>.expect("tl"); static C: std::cell::RefCell<i32> = panic!("in tl {}", 5); }
fn main() { 
 static Q: LazyLock<i32> = LazyLock::new(|| "x".parse().unwrap());
 let _ = std::panic::catch_unwind(|| *P); let _ = std::panic::catch_unwind(|| V.len()); let _ = std::panic::catch_unwind(|| F(3)); let _ = std::panic::catch_unwind(|| G(0)); let _ = std::panic::catch_unwind(|| T.with(|x| *x)); let _ = std::panic::catch_unwind(|| C.with(|x| *x.borrow()));
 let _ = std::panic::catch_unwind(|| *Q);
 let _ = std::panic::catch_unwind(|| *P);
}
