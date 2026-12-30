#![allow(unused_parens, clippy::unit_arg, clippy::unit_cmp)]
// A loop, an `if` or a call that gives nothing gives a `()`, also where somebody only looks at it.
use std::iter;

struct D(u8);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn unit(_: (), n: u8) {
    println!("unit {n}");
}

fn say(n: u8) {
    println!("say {n}");
}

fn main() {
    unit(for _ in iter::once(()) {}, 1);
    unit(for d in iter::once(D(1)) { println!("in {}", d.0) }, 2);
    match (&(for _ in iter::once(()) {}), &()) {
        (a, b) => println!("{}", a == b),
    }
    match (for _ in iter::once(D(3)) {}, ()) {
        (a, b) => println!("{}", a == b),
    }
    let v = [for _ in vec![D(4)] {}, while false {}, for _ in 0..2 {}];
    println!("{v:?}");
    let mut n = 0;
    match (&(while n < 3 { n += 1 }), &(if n == 3 { n += 1 }), &(n += 1), &say(n)) {
        (a, b, c, d) => println!("{a:?} {b:?} {c:?} {d:?} {}", a == b && c == d),
    }
    match (&({ say(1); }), &(match n { 5 => say(2), _ => {} }), &(loop { break })) {
        t => println!("{t:?}"),
    }
    println!("{:?} {:?} {:?}", for _ in 0..1 {}, say(3), if n > 100 { say(4) });
    assert_eq!(for _ in iter::once(D(5)) {}, ());
}
