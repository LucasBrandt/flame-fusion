// Calls by the path of a trait, 24 deep in each other's arguments: each has to be gone through once, or this never ends.
use std::iter::once;

macro_rules! nest {
    () => { 0 };
    (x $($rest:tt)*) => {{
        let mut v: Vec<i32> = Vec::new();
        <Vec<i32> as Extend<_>>::extend(&mut v, once(nest!($($rest)*)));
        v.len() as i32 + v[0]
    }};
}

fn main() {
    println!("{}", nest!(x x x x x x x x x x x x x x x x x x x x x x x x));
    let s = String::from(<String as From<&str>>::from(&String::from(String::from("a").as_str())));
    println!("{}", s);
}
