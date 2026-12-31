// A copy, a sum or a default of a T is a T, and has the methods that were promised of T.
mod copies {
    trait Named { fn name(&self) -> String; }
    struct P(u32);
    impl P { fn name(&self) -> String { "OWN".into() } }
    impl Named for P { fn name(&self) -> String { "trait".into() } }
    impl Clone for P { fn clone(&self) -> P { P(self.0 + 1) } }
    fn a<T: Named + Clone>(t: T) -> String { let u = t.clone(); let r = &u; let v = r.clone(); format!("{} {} {}", u.name(), v.name(), (&&t).clone().name()) }
    fn b<T: Named + Clone>(t: &T) -> String { let u = t.clone(); let w = Clone::clone(t); let l = vec![u.clone(), w.clone()]; let m = l.clone(); format!("{} {} {}", u.name(), w.name(), m[0].name()) }
    fn c<T: Named + ToOwned<Owned = T>>(t: &T) -> String { t.to_owned().name() }
    fn d<T: Named + Default>() -> String { T::default().name() }
    impl Default for P { fn default() -> P { P(0) } }
    fn e<T: Named + std::ops::Add<Output = T> + Clone>(t: T) -> String { let s = t.clone() + t; s.name() }
    impl std::ops::Add for P { type Output = P; fn add(self, o: P) -> P { P(self.0 + o.0) } }
    pub fn main() { println!("{} | {} | {} | {} | {}", a(P(1)), b(&P(2)), c(&P(3)), d::<P>(), e(P(4))); println!("{}", P(3).clone().name()); }
}

mod sums {
    use std::ops::*;
    trait Num: Copy + Add<Output = Self> + Mul<Output = Self> + Neg<Output = Self> { fn abs(self) -> Self; fn pow(self, n: u32) -> String; fn min(self, o: Self) -> String; }
    impl Num for i32 { fn abs(self) -> i32 { 1000 } fn pow(self, n: u32) -> String { format!("own pow {} {}", self, n) } fn min(self, _: i32) -> String { "own min".into() } }
    fn a<T: Num + std::fmt::Display>(x: T, y: T) -> String { format!("{} {} {} {} {}", x.abs(), (x + y).abs(), (x * y).pow(2), (-x).abs(), (x + y).min(x)) }
    fn b<T: Copy + Sub<Output = U>, U: Num + std::fmt::Display>(x: T, y: T) -> String { let d = x - y; format!("{} {}", d.abs(), d.pow(3)) }
    fn c<T: Num + AddAssign + std::iter::Sum>(v: &[T]) -> String { let mut s = v[0]; for x in v { s += *x; } let t: T = v.iter().copied().sum(); s.pow(1) + &t.pow(2) + &v.iter().fold(v[0], |a, b| a + *b).pow(5) }
    pub fn main() { println!("{} | {} | {}", a(-3, 4), b(3, 7), c(&[1, 2, 3])); }
}

mod others {
    // more tags: what else gives a T back
    use std::ops::*; use std::collections::*; use std::rc::Rc; use std::cell::{Cell, RefCell};
    trait Foo { fn name(&self) -> String; fn len(&self) -> usize { 42 } }
    #[derive(Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)] struct S(u32); impl S { fn name(&self) -> &str { "INHERENT" } fn len(&self) -> usize { 0 } } impl Foo for S { fn name(&self) -> String { format!("S{}", self.0) } }
    impl Foo for String { fn name(&self) -> String { "string".into() } }
    struct W<T> { t: T, v: Vec<T>, m: HashMap<u8, T> }
    impl<T: Foo + Clone + Default> W<T> { fn go(&mut self) { println!("{} {} {}", self.t.name(), self.v[0].name(), self.m[&1].name()); let o = std::mem::take(&mut self.t); println!("{}", o.name()); let r = std::mem::replace(&mut self.v[0], o); println!("{} {}", r.name(), self.v.iter().map(|x| x.name()).collect::<String>()); println!("{}", self.m.get(&1).cloned().unwrap_or_default().name()); println!("{}", self.m.entry(3).or_default().name()); } }
    fn many<T: Foo + Clone + Ord + Copy>(v: Vec<T>) { let m = v.iter().max().unwrap(); println!("{} {}", m.name(), v.iter().copied().min().unwrap().name()); println!("{}", v[0].max(v[1]).name()); println!("{}", std::cmp::max(v[0], v[1]).name()); let mut b: BinaryHeap<T> = v.iter().copied().collect(); println!("{}", b.pop().unwrap().name()); let c = Cell::new(v[0]); println!("{}", c.get().name()); let r = Rc::new(RefCell::new(v[0])); println!("{}", r.borrow().name()); println!("{}", r.borrow_mut().name()); for (i, x) in v.iter().enumerate() { println!("{} {}", i, x.name()); } let [a, d] = [v[0], v[1]]; println!("{} {}", a.name(), d.name()); if let [x, .., y] = &v[..] { println!("{} {}", x.name(), y.name()); } println!("{}", v.iter().fold(v[0], |a, b| if a > *b { a } else { *b }).name()); println!("{} {}", v[0].len(), v.len()); println!("{} {}", v[0].min(v[1]).name(), v[0].clamp(v[1], v[2]).name()); }
    pub fn main() { W { t: S(1), v: vec![S(2), S(3)], m: HashMap::from([(1, S(4))]) }.go(); many(vec![S(5), S(6), S(7)]); W { t: "a".to_string(), v: vec!["b".to_string()], m: HashMap::from([(1, "c".to_string())]) }.go(); }
}

mod numbers {
    use std::ops::*;
    trait Real: Copy + Add<Output = Self> + Sub<Output = Self> { fn abs(self) -> Self; fn two() -> Self; }
    impl Real for f64 { fn abs(self) -> f64 { println!("own abs"); if self < 0.0 { -self } else { self } } fn two() -> f64 { 2.0 } }
    struct V<T> { x: T, y: T }
    impl<T: Real> V<T> { fn norm(&self) -> T { (self.x - self.y).abs() + (self.x.add(self.y)).abs() + (T::two() - self.x).abs() } }
    fn sum<T: Real + AddAssign, I: Iterator<Item = T>>(it: I) -> T { let mut s = T::two(); for x in it { s += x.abs(); s = s + (s - x).abs(); } s }
    fn by_ref<'a, T>(a: &'a T, b: &'a T) -> T where &'a T: Mul<Output = T>, T: Real { (a * b).abs() }
    pub fn main() { println!("{}", V { x: 1.0, y: 3.5 }.norm()); println!("{}", sum([1.0, -2.0].into_iter())); println!("{}", by_ref(&2.0, &-4.0)); }
}

fn main() {
    copies::main();
    sums::main();
    others::main();
    numbers::main();
}
