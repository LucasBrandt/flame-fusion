// The max, min and clamp of a reference or a Box are not those that the type itself has.
use std::cmp::Ordering;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
struct K(i32);
impl Ord for K {
    fn cmp(&self, o: &K) -> Ordering { println!("cmp"); self.0.cmp(&o.0) }
    fn max(self, o: K) -> K { println!("max"); if self.0 > o.0 { self } else { o } }
    fn min(self, o: K) -> K { println!("min"); if self.0 > o.0 { o } else { self } }
    fn clamp(self, a: K, b: K) -> K { println!("clamp"); if self.0 < a.0 { a } else if self.0 > b.0 { b } else { self } }
}
fn g<T: Ord>(a: T, b: T) -> T { a.max(b) }
fn main() {
    let (a, b) = (K(1), K(2));
    println!("1 {:?}", a.max(b));
    println!("2 {:?}", (&a).max(&b));
    println!("3 {:?}", Ord::max(&a, &b));
    println!("4 {:?}", std::cmp::max(&a, &b));
    println!("5 {:?}", g(&a, &b));
    println!("6 {:?}", g(a, b));
    println!("7 {:?}", Box::new(a).max(Box::new(b)));
    println!("8 {:?}", std::cmp::min(Box::new(a), Box::new(b)));
    println!("9 {:?}", [a, b].iter().max());
    println!("10 {:?}", [a, b].into_iter().max());
    println!("11 {:?}", [a, b].iter().copied().min());
    println!("12 {:?}", Ord::clamp(&a, &b, &b));
    println!("13 {:?}", g(Box::new(a), Box::new(b)));
    println!("14 {:?}", [Box::new(a), Box::new(b)].into_iter().max());
    println!("15 {:?}", Some(a).max(None));
    println!("16 {:?}", [a, b].iter().map(|x| x.0).max());
    println!("17 {:?}", std::cmp::max(std::rc::Rc::new(a), std::rc::Rc::new(b)));
    println!("19 {:?}", <&K as Ord>::min(&a, &b));
    println!("20 {:?}", <K as Ord>::min(a, b));
    println!("21 {:?}", K::max(a, b));
    println!("22 {:?}", Ord::max(a, b));
    println!("18 {:?}", std::cmp::max(std::cmp::Reverse(a), std::cmp::Reverse(b)));
}
