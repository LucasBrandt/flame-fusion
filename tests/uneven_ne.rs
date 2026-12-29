// exit: 101
use std::collections::{VecDeque, HashSet};
#[derive(Debug, Clone)]
struct Odd(i32);
impl PartialEq for Odd { fn eq(&self, o: &Odd) -> bool { self.0 == o.0 } fn ne(&self, o: &Odd) -> bool { println!("ne {} {}", self.0, o.0); self.0 == o.0 } }
#[derive(PartialEq, Debug)]
struct Name(String);
impl PartialEq<str> for Name { fn eq(&self, o: &str) -> bool { self.0 == o } fn ne(&self, o: &str) -> bool { println!("ne str"); self.0 != o } }
impl<'a> PartialEq<&'a str> for Name { fn eq(&self, o: &&'a str) -> bool { self.0 == *o } fn ne(&self, _: &&'a str) -> bool { println!("ne &str"); true } }
fn main() {
    let a: VecDeque<Odd> = [Odd(1), Odd(2)].into(); let b = a.clone();
    println!("{} {}", a != b, a == b);
    let c = vec![a.clone()]; let d = vec![b.clone()];
    println!("{} {}", c != d, c == d);
    let e = Some(a.clone()); let f = Some(b.clone());
    println!("{} {}", e != f, e == f);
    let g: VecDeque<VecDeque<Odd>> = [a.clone()].into(); let h: VecDeque<VecDeque<Odd>> = [b.clone()].into();
    println!("{} {}", g != h, g == h);
    println!("{}", (a.clone(), 1) != (b.clone(), 1));
    println!("{}", vec![Odd(1)] != vec![Odd(1)]);
    println!("{}", [Odd(1)] != [Odd(1)]);
    println!("{}", a != vec![Odd(1), Odd(2)]);
    let n = Name("x".into());
    println!("{} {}", n != *"x", n != "x");
    println!("{} {}", n == *"x", n == "x");
    assert_ne!(n, "x");
}
