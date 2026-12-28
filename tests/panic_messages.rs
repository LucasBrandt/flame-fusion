// What panics say, and whether they say it as a &str or a String.
use std::panic;
fn msg(f: impl FnOnce() + panic::UnwindSafe) -> String {
    let e = panic::catch_unwind(f).unwrap_err();
    if let Some(s) = e.downcast_ref::<&str>() { format!("&str {s}") } else if let Some(s) = e.downcast_ref::<String>() { format!("String {s}") } else { "?".into() }
}
fn id<T>(x: T) -> T { std::hint::black_box(x) }
fn main() {
    panic::set_hook(Box::new(|_| {}));
    println!("{}", msg(|| { let _ = id(255u8) + id(1); }));
    println!("{}", msg(|| { let _ = id(0u8) - id(1); }));
    println!("{}", msg(|| { let _ = id(i32::MAX) * id(2); }));
    println!("{}", msg(|| { let _ = -id(i32::MIN); }));
    println!("{}", msg(|| { let _ = id(1) / id(0); }));
    println!("{}", msg(|| { let _ = id(1) % id(0); }));
    println!("{}", msg(|| { let _ = id(1u32) % id(0); }));
    println!("{}", msg(|| { let _ = id(i32::MIN) / id(-1); }));
    println!("{}", msg(|| { let _ = id(i32::MIN) % id(-1); }));
    println!("{}", msg(|| { let _ = id(1u8) << id(9); }));
    println!("{}", msg(|| { let _ = id(1u8) >> id(9); }));
    println!("{}", msg(|| { let mut x = id(250u8); x += id(10); id(x); }));
    println!("{}", msg(|| { let _ = id(i32::MIN).abs(); }));
    println!("{}", msg(|| { let _ = id(10i32).pow(id(20)); }));
    println!("{}", msg(|| { let _ = id(0u32).ilog2(); }));
    println!("{}", msg(|| { let _ = id(5u32).div_ceil(id(0)); }));
    println!("{}", msg(|| { let _ = id(5i32).rem_euclid(id(0)); }));
    println!("{}", msg(|| { let _ = id(5i32).div_euclid(id(0)); }));
    println!("{}", msg(|| { let _ = [1u8, 255].iter().sum::<u8>(); }));
    println!("{}", msg(|| { let _ = id("x").parse::<i32>().unwrap(); }));
    println!("{}", msg(|| { let _ = id("héllo")[..id(2)].len(); }));
    println!("{}", msg(|| { let _ = id("hello")[id(3)..id(2)].len(); }));
    println!("{}", msg(|| { let _ = id("hello")[id(3)..id(9)].len(); }));
    println!("{}", msg(|| { let _ = 'a'.to_digit(id(40)); }));
    println!("{}", msg(|| { let _ = id(1.0f64).clamp(id(2.0), id(1.0)); }));
    println!("{}", msg(|| { assert!(id(1) == 2); }));
    println!("{}", msg(|| { assert!(id(1) == 2, "x {}", 5); }));
    println!("{}", msg(|| { assert_eq!(id(1), 2, "x {}", 5); }));
    println!("{}", msg(|| { assert_ne!(id(1), 1); }));
    println!("{}", msg(|| { panic!("plain"); }));
    println!("{}", msg(|| { panic!("{}", "inlined"); }));
    println!("{}", msg(|| { panic!("x{}", id(1)); }));
    println!("{}", msg(|| { unreachable!(); }));
    println!("{}", msg(|| { unreachable!("a {}", 1); }));
    println!("{}", msg(|| { todo!(); }));
    println!("{}", msg(|| { unimplemented!("later"); }));
    println!("{}", msg(|| { None::<i32>.unwrap(); }));
    println!("{}", msg(|| { None::<i32>.expect("wanted"); }));
    println!("{}", msg(|| { Err::<i32, &str>("bad").unwrap(); }));
    println!("{}", msg(|| { Err::<i32, &str>("bad").expect("oh"); }));
    println!("{}", msg(|| { id(vec![1])[id(3)]; }));
    println!("{}", msg(|| { let mut s = String::from("é"); s.insert(1, 'x'); }));
    println!("{}", msg(|| { let mut s = String::from("é"); s.truncate(1); }));
    println!("{}", msg(|| { let mut s = String::from("é"); s.remove(2); }));
    println!("{}", msg(|| { let mut s = String::from("é"); s.split_off(1); }));
    println!("{}", msg(|| { let _ = "é".split_at(1); }));
    println!("{}", msg(|| { let _ = i32::from_str_radix("1", id(50)); }));
}
