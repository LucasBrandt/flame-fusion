mod deep;
pub use deep::dig;

pub fn third(v: &[i32]) -> i32 {
    v[2]
}

#[track_caller]
pub fn positive(n: i32) -> i32 {
    if n < 0 {
        panic!("{n} is negative");
    }
    n
}

#[macro_export]
macro_rules! must {
    ($e:expr) => {
        $e.expect("must")
    };
}
