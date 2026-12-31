// A `&mut Holder<u8>` as a `&mut Holder<dyn Shape>`, and then its owner goes on with the u8, or the bool.
use std::collections::*; use std::fmt::Debug;
trait Shape: Debug { fn area(&self) -> i64; fn grow(&mut self) {} }
impl Shape for bool { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self = !*self } }
impl Shape for Option<i32> { fn area(&self) -> i64 { self.map_or(0, |x| x as i64) } fn grow(&mut self) { *self = None } }
impl Shape for String { fn area(&self) -> i64 { self.len() as i64 } fn grow(&mut self) { self.push('!') } }
impl Shape for (i32, i32) { fn area(&self) -> i64 { (self.0 * self.1) as i64 } fn grow(&mut self) { self.0 += 1 } }
impl Shape for u8 { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self += 1 } }
impl Shape for f64 { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self /= 0.0 } }
impl Shape for Vec<i32> { fn area(&self) -> i64 { self.len() as i64 } fn grow(&mut self) { self.push(1) } }
impl Shape for char { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self = 'z' } }
impl Shape for () { fn area(&self) -> i64 { 0 } }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)] enum E { A, B(i32) }
impl Shape for E { fn area(&self) -> i64 { 1 } fn grow(&mut self) { *self = E::B(4) } }
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)] struct Holder<T: ?Sized> { n: i32, x: T }
impl<T> Holder<T> { fn get(&self) -> &T { &self.x } fn mt(&mut self) -> &mut T { &mut self.x } fn into(self) -> T { self.x } fn put(&mut self, x: T) -> T { std::mem::replace(&mut self.x, x) } }
fn poke(h: &mut Holder<dyn Shape>) { h.n += 1; h.x.grow(); println!("area {} {:?}", h.x.area(), h); }
fn h<T>(x: T) -> Holder<T> { Holder { n: 0, x } }
fn main() {
    let mut a = h(true); poke(&mut a);
    if a.x { println!("yes") } else { println!("no") } println!("{} {:?} {}", !a.x, a.x, a.x as i32); println!("{}", a.x && true);
    println!("{}", if *a.get() { 1 } else { 2 }); *a.mt() = true; println!("{:?}", a); println!("{:?}", a.put(false)); println!("{}", a.into());
    let mut a = h(Some(3)); poke(&mut a); a.x = Some(4); poke(&mut a); println!("{:?}", a.x.is_none());
    match a.x { Some(n) => println!("some {n}"), None => println!("none") } if let None = a.x { println!("none") }
    let mut a = h(String::from("ab")); poke(&mut a); println!("{} {:?} {}", a.x, a.x.as_str() == "ab!", a.x.clone() + "c"); match a.x.as_str() { "ab!" => println!("m"), _ => println!("?") } let s = a.into(); println!("{s}{}", s.len());
    let mut a = h((2, 3)); poke(&mut a); let (p, q) = a.x; println!("{p} {q} {}", a.x.0); a.x.1 = 9; println!("{:?} {:?}", a, a.x == (3, 9));
    let mut a = h(5u8); poke(&mut a); let mut m = HashMap::new(); m.insert(6u8, "six"); println!("{:?} {:?}", m.get(&a.x), m.get(a.get()));
    let mut m = HashSet::new(); m.insert(h(6u8)); println!("{} {:?}", m.contains(&Holder { n: 1, x: 6 }), { m.insert(a.clone()); m.contains(&Holder { n: 1, x: 6u8 }) });
    println!("{} {:?} {}", a.x.pow(2), a.x.checked_mul(50), a.x.max(3)); println!("{:?}", [1u8, 6].contains(&a.x)); println!("{:?}", vec![6u8] == vec![a.x]); println!("{:?}", a.x..9);
    println!("{:?}", a < Holder { n: 1, x: 7 }); let mut z = vec![a.x, 1]; z.sort(); println!("{z:?}"); println!("{}", match a.x { 0..=5 => "low", _ => "high" });
    let mut a = h(1.5f64); poke(&mut a); println!("{} {} {:e}", a.x, a.x.is_infinite(), a.x); println!("{}", a.x > 1.0); println!("{:?}", a.x as u8);
    let mut a = h(vec![3, 2]); poke(&mut a); a.x.sort(); println!("{:?} {:?}", a.x, a.x == [1, 2, 3]); for i in &a.x { print!("{i} ") } a.x.extend(vec![8]); println!("{:?}", a.x.iter().sum::<i32>()); let [x, y, ..] = a.x[..] else { panic!() }; println!("{x}{y}"); println!("{:?}", a.into());
    let mut a = h('c'); poke(&mut a); println!("{:?} {} {}", a.x, a.x, a.x.is_alphabetic()); match a.x { 'a'..='y' => println!("a-y"), 'z' => println!("z"), _ => {} } let s: String = vec![a.x, 'b'].into_iter().collect(); println!("{s}");
    let mut a = h(()); poke(&mut a); println!("{:?} {}", a.x, a.x == ());
    let mut a = h(E::A); poke(&mut a); match a.x { E::A => println!("A"), E::B(n) => println!("B{n}") } println!("{}", a.x == E::B(4)); println!("{}", matches!(a.x, E::B(_))); println!("{:?}", a.x.max(E::A));
}
