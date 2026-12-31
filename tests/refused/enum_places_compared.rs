// refused: in a program that asks where a `E` is
use std::cmp::Ordering;
#[derive(Clone, Copy, Debug)] enum E { A, B(i32), C }
impl E { fn n(&self) -> i32 { match self { E::A => 0, E::B(n) => *n, E::C => 1 } } }
impl PartialEq for &E { fn eq(&self, o: &&E) -> bool { self.n() == o.n() } }
fn main() { println!("{}", at(&E::A) % 4 == 0);
    let (a, b, c) = (E::A, E::B(1), E::C);
    let p = &b as *const E; println!("{} {}", p as usize % 4, unsafe { (*p).n() });
    println!("{} {} {}", &a == &b, &b == &c, &b != &c);
    println!("{} {}", Some(&b) == Some(&c), vec![&b, &a] == [&c, &a]);
}
fn at(e: &E) -> usize { e as *const E as usize }
