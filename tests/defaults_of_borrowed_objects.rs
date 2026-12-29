// Default methods where a reference to a trait object, or a box of one, has an impl of its own.
// &mut dyn, Box<dyn>, &dyn with impls for references and default methods
use std::rc::Rc;
trait Rng { fn next(&mut self) -> u64; fn below(&mut self, n: u64) -> u64 { self.next() % n } fn name(&self) -> String { "plain".into() } fn pick<T>(&mut self, v: Vec<T>) -> T where Self: Sized { let i = self.below(v.len() as u64) as usize; v.into_iter().nth(i).unwrap() } }
impl<R: Rng + ?Sized> Rng for &mut R { fn next(&mut self) -> u64 { println!("ref"); (**self).next() } fn name(&self) -> String { format!("&mut {}", (**self).name()) } }
impl<R: Rng + ?Sized> Rng for Box<R> { fn next(&mut self) -> u64 { println!("box"); (**self).next() } }
struct Pcg(u64);
impl Rng for Pcg { fn next(&mut self) -> u64 { self.0 += 7; self.0 } fn below(&mut self, n: u64) -> u64 { println!("own below"); self.next() % n } }
fn between<R: Rng>(rng: &mut R, n: u64) -> u64 { rng.below(n) + 100 * rng.next() }
fn by_value<R: Rng>(mut rng: R) -> (u64, String) { (rng.below(5), rng.name()) }
fn through(mut rng: &mut dyn Rng) -> u64 { println!("{}", rng.name()); let p = Rng::pick(&mut rng, vec![1, 2, 3]); p + between(&mut rng, 5) + rng.below(3) }
trait Shape { fn area(&self) -> f64; fn twice(&self) -> f64 { self.area() * 2.0 } fn describe(&self) -> String { format!("shape of {}", self.twice()) } }
impl<S: Shape + ?Sized> Shape for &S { fn area(&self) -> f64 { (**self).area() + 0.5 } }
impl<S: Shape + ?Sized> Shape for Rc<S> { fn area(&self) -> f64 { (**self).area() } fn describe(&self) -> String { format!("shared {}", (**self).describe()) } }
struct Sq(f64); impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
fn show<S: Shape>(s: S) -> String { format!("{} {} {}", s.area(), s.twice(), s.describe()) }
fn show_ref<S: Shape + ?Sized>(s: &S) -> String { format!("{} {} {}", s.area(), s.twice(), s.describe()) }
fn main() {
    let mut p = Pcg(1);
    println!("{}", through(&mut p));
    println!("{:?}", by_value(&mut p));
    println!("{:?}", by_value(&mut &mut p));
    { let d: &mut dyn Rng = &mut p; println!("{:?}", by_value(d)); }
    let b: Box<dyn Rng> = Box::new(Pcg(3)); println!("{:?}", by_value(b));
    let mut b: Box<dyn Rng> = Box::new(Pcg(3)); println!("{} {}", between(&mut b, 9), b.below(4)); println!("{}", (*b).below(4)); println!("{}", through(&mut b)); println!("{}", through(&mut *b));
    let s: &dyn Shape = &Sq(2.0);
    println!("{}\n{}\n{}\n{}", show(s), show(&s), show_ref(s), show_ref(&s));
    let r: Rc<dyn Shape> = Rc::new(Sq(3.0));
    println!("{}\n{}\n{}\n{}", show(r.clone()), show(&r), show_ref(&r), show_ref(&*r));
    println!("{} {}", s.describe(), r.describe());
    let v: Vec<&dyn Shape> = vec![s, &r, &Sq(1.0)]; println!("{:?}", v.iter().map(|x| x.twice()).collect::<Vec<_>>()); println!("{:?}", v.iter().map(show).collect::<Vec<_>>());
}
