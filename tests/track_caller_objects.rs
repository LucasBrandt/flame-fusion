// A #[track_caller] function that became a trait object is called from within core, by a line that depends on which trait it is.
use std::panic::Location;

#[track_caller] fn at() -> u32 { Location::caller().line() }
#[track_caller] fn at1(n: u32) -> u32 { Location::caller().line() * 1000 + n }
struct S; impl S { #[track_caller] fn m(&self) -> u32 { Location::caller().line() } #[track_caller] fn new() -> u32 { Location::caller().line() } }
fn call_dyn(f: &dyn Fn() -> u32) -> u32 { f() }
fn call_mut(f: &mut dyn FnMut() -> u32) -> u32 { f() }
fn call_once(f: Box<dyn FnOnce() -> u32>) -> u32 { f() }
struct H { f: Box<dyn Fn(u32) -> u32>, g: Option<Box<dyn FnMut(u32) -> u32 + Send>> }
fn give() -> Box<dyn Fn() -> u32> { Box::new(at) }
fn through<F: Fn() -> u32 + 'static>(f: F) -> Box<dyn Fn() -> u32> { Box::new(f) }
fn main() {
    println!("{}", call_dyn(&at)); println!("{}", call_mut(&mut at)); println!("{}", call_once(Box::new(at)));
    let mut h = H { f: Box::new(at1), g: Some(Box::new(at1)) }; println!("{} {}", (h.f)(1), h.g.as_mut().unwrap()(2));
    println!("{}", give()());
    let f = at; println!("{}", f()); println!("{}", call_dyn(&f)); let d: &dyn Fn() -> u32 = &f; println!("{}", d());
    let v: Vec<Box<dyn Fn() -> u32>> = vec![Box::new(at), Box::new(S::new), Box::new(|| at()), Box::new(|| 5)]; println!("{:?}", v.iter().map(|f| f()).collect::<Vec<_>>());
    println!("{}", through(at)()); println!("{}", through(|| at())());
    let r: std::rc::Rc<dyn Fn(&S) -> u32> = std::rc::Rc::new(S::m); println!("{}", r(&S));
    let p: fn() -> u32 = at; println!("{}", p()); println!("{}", call_dyn(&p)); let b: Box<dyn Fn() -> u32> = Box::new(p); println!("{}", b());
    let t: [&dyn Fn() -> u32; 2] = [&at, &S::new]; println!("{} {}", t[0](), t[1]());
    println!("{:?}", Some(3).map(at1)); let o: Option<&dyn Fn(u32) -> u32> = Some(&at1); println!("{:?}", o.map(|f| f(4))); println!("{:?}", [1].iter().copied().map(&*h.f).collect::<Vec<_>>());
}
