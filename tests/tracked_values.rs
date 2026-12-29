// exit: 101
use std::panic::Location;
#[track_caller]
fn loc() -> u32 { Location::caller().line() }
#[track_caller]
fn boom(x: i32) -> i32 { if x == 0 { panic!("boom") } x }
fn main() {
    let f = loc;
    println!("{}", f() == line!());
    let fs = [loc, loc];
    println!("{}", fs[0]() == line!());
    let g: fn() -> u32 = loc;
    println!("{}", g() == line!());
    let v: Vec<u32> = [1,2].iter().map(|_| f()).collect();
    println!("{}", v[0] == line!() - 1);
    fn call<F: Fn() -> u32>(f: F) -> u32 { f() }
    println!("{}", call(loc) == line!() - 1);
    let h = boom;
    h(1);
    let _ = std::panic::catch_unwind(|| { let b = boom; b(0) });
    println!("{:?}", [1].map(boom));
    h(0);
}
