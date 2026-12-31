macro_rules! s { ($($t:tt)*) => { stringify!($($t)*) } }
macro_rules! len { ($($t:tt)*) => { [$(stringify!($t)),*].len() } }
macro_rules! two { ($a:expr) => { $a * 2 } }
fn said(f: impl FnOnce()) { let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_err(); println!("{}", e.downcast_ref::<String>().cloned().unwrap_or_else(|| e.downcast_ref::<&str>().unwrap().to_string())); }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    said(|| assert!(s!(a b) == "x"));
    said(|| assert!(len!(a b) == 3));
    said(|| assert!(two!(1 + 1) == 3));
    said(|| assert!(two!(1 + 1) + len!(a) == 3));
    said(|| assert!(!(two!(4) > 3)));
    said(|| assert!(vec![1].len() > 3));
    said(|| assert!(two!(two!(3)) > 100 && true));
    said(|| assert!({ let x = two!(3); x } > 100));
    said(|| assert!(concat!("a", "b") == "x"));
    said(|| assert!(stringify!(a b) == "x"));
    said(|| assert!(s!(a b).len() > 100));
    said(|| assert!(s![a b] == "x"));
    more::run();
}
#[test] fn t() {}
mod more {
    macro_rules! one { () => { 1 } }
    macro_rules! three { () => { 3 } }
    pub fn run() {
        super::said(|| std::assert_matches!(2, one!() | three!()));
        super::said(|| std::assert_matches!(2, x if x == three!(), "no {}", one!()));
        super::said(|| std::debug_assert_matches!(Some(2), Some(one!())));
        super::said(|| debug_assert!(one!() > three!()));
        super::said(|| assert!(one!() > three!(),));
        super::said(|| assert!([1, 2].iter().any(|a| { let b = Vec::<(u8, u8)>::new(); *a > three!() })));
        super::said(|| assert_eq!(one!(), three!()));
        super::said(|| assert_ne!(one!(), one!(), "{}", three!()));
        dbg!(one!(), three!() + 1);
        dbg!(dbg!(one!()) + 1,);
    }
}
