// Arguments of a format string: each evaluated once, in the order written, before anything prints.
use std::cell::Cell;
use std::fmt::Write;
fn next(n: &mut i32) -> i32 { *n += 1; print!("<{n}>"); *n }
fn bump(c: &Cell<i32>) -> i32 { c.set(c.get() + 1); c.get() }
struct S { c: Cell<i32>, n: i32 }
fn main() {
    let mut n = 0;
    println!("{0} {0} {}", next(&mut n));
    println!("{1} {0} {1}", next(&mut n) * 10, { n += 5; n });
    println!("{n} {} {n}", next(&mut n));
    let c = Cell::new(1);
    println!("{:?} {} {:?} {}", c, bump(&c), c.get(), bump(&c));
    let s = S { c, n: 4 };
    println!("{} {:?} {}", s.n, s.c, bump(&s.c));
    let v = vec![3usize, 1, 2];
    println!("{:>1$} {:>1$} {}", v.len(), v.iter().sum::<usize>(), v.iter().max().unwrap());
    let mut out = String::new();
    write!(out, "{0}{0:>3}", next(&mut n)).unwrap();
    println!("{out}");
    assert!(n > 0, "{0} {0}", next(&mut n));
    println!("{n} {:w$.p$}", 1.5, w = next(&mut n) as usize, p = 2);
    let text = format!("{b}{a}{b}", a = next(&mut n), b = bump(&s.c));
    println!("{text}");
}
