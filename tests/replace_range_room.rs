// replace_range checks its range as slices do, also in a program that asks for capacities.
use std::panic::catch_unwind;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut s = String::with_capacity(4);
    s.push_str("a世b");
    println!("{} {}", s, s.capacity());
    s.replace_range(1..4, "xy");
    println!("{} {}", s, s.capacity());
    s.replace_range(..1, "0123456789");
    println!("{} {}", s, s.capacity());
    for (a, b) in [(2, 5), (1, 3), (0, 9), (7, 9), (4, 1)] {
        let e = catch_unwind(move || String::from("a世b").replace_range(a..b, "")).unwrap_err();
        println!("{:?}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())));
    }
}
