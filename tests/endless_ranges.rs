use std::panic::{catch_unwind, AssertUnwindSafe as A};
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    macro_rules! t { ($($b:tt)*) => { println!(" {:?}", catch_unwind(A(|| { $($b)* })).is_err()) } }
    t!(for i in 250u8.. { print!("{i} "); });
    t!(for (i, x) in (125i8..).zip(0..) { print!("{i},{x} "); });
    t!((65533u16..).for_each(|x| print!("{x} ")););
    t!((i32::MAX - 2..).map(|x| { print!("{x} "); x }).count(););
    t!(print!("{:?}", (253u8..).take(2).collect::<Vec<_>>()););
    t!(print!("{:?}", (253u8..).take(3).collect::<Vec<_>>()););
    t!(print!("{:?}", (0u8..).nth(255)););
    t!(print!("{:?}", (0u8..).nth(254)););
    t!(let mut r = 254u8..; print!("{:?} {:?} ", r.next(), r); print!("{:?}", r.next()););
    t!(let mut r = 0u8..; r.next(); print!("{:?} {:?} {}", r, r.start, r.contains(&7)););
    t!(print!("{:?}", (0u8..).step_by(100).take(3).collect::<Vec<_>>()););
    t!(print!("{:?}", (0u8..).zip("abc".chars()).last()););
    t!(let c = (0u8..).skip(250); for x in c { print!("{x} ") });
    t!(for (x, y) in (0u8..).zip(vec![1; 300]) { if x > 253 { print!("{x} {y} ") } });
    t!(print!("{:?}", ('a'..).take(3).collect::<String>()););
}
