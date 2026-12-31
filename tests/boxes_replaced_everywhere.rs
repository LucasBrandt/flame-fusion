use std::fmt::{self, Debug, Display, Write as W};
use std::error::Error;
use std::any::Any;
use std::collections::HashMap;
trait Sh: Debug { fn a(&self) -> f64; fn set(&mut self, k: f64); }
#[derive(Debug, Clone)] struct C(f64); #[derive(Debug, Clone)] struct R { w: f64, h: f64 }
impl Sh for C { fn a(&self) -> f64 { self.0 } fn set(&mut self, k: f64) { self.0 = k; } } impl Sh for R { fn a(&self) -> f64 { self.w * self.h } fn set(&mut self, k: f64) { self.w = k; } }
impl From<f64> for Box<dyn Sh> { fn from(x: f64) -> Self { Box::new(C(x)) } }
fn show<T: Debug + ?Sized>(t: &T) { println!("{:?}", t); } fn disp<T: Display>(t: &mut T, o: T) { println!("{}", t); *t = o; println!("{t:>5}"); }
fn dflt<T: Default + Debug>(t: &mut T) { *t = T::default(); println!("{:?}", t); }
fn call<F: FnMut(i32) -> i32>(f: &mut F, g: F) -> i32 { let x = f(1); *f = g; x + f(2) + (*f)(3) }
fn once<F: FnOnce() -> String>(f: &mut Option<F>, g: F) -> String { let a = f.replace(g).unwrap()(); a + &f.take().unwrap()() }
struct Wr<T>(T); impl<T: AsMut<dyn Sh>> Wr<T> { fn go(&mut self) { self.0.as_mut().set(9.0); } }
impl PartialEq for dyn Sh { fn eq(&self, o: &dyn Sh) -> bool { self.a() == o.a() } } impl PartialOrd for dyn Sh { fn partial_cmp(&self, o: &dyn Sh) -> Option<std::cmp::Ordering> { self.a().partial_cmp(&o.a()) } }
fn main() {
    let mut b: Box<dyn Sh> = Box::new(C(1.0)); { let r = &mut b; show(r); show(&**r); println!("{:?} {:#?}", r, r); *r = Box::new(R { w: 1.0, h: 2.0 }); show(r); *r = 5.0.into(); r.set(4.0); show(r); println!("{}", *r == Box::<dyn Sh>::from(4.0)); }
    let mut w = Wr(b); w.go(); show(&w.0); let mut v: Vec<Box<dyn Sh>> = vec![3.0.into(), Box::new(R { w: 1.0, h: 2.0 }), 1.0.into()]; show(&v); for x in v.iter_mut() { if x.a() == 2.0 { *x = 7.0.into(); } else { x.set(0.5); } } show(&v); if let Some(x) = v.last_mut() { let old = std::mem::replace(x, Box::new(R { w: 3.0, h: 3.0 })); show(&old); } show(&v);
    let mut d: Box<dyn Display> = Box::new(5); disp(&mut d, Box::new("ab")); disp(&mut d, Box::new('c')); println!("{:?}", d.to_string());
    let mut e: Box<dyn Error> = "x".into(); disp(&mut e, Box::new(fmt::Error)); println!("{:?} {}", e, e.source().is_none()); { let r = &mut e; println!("{:?} {}", r.downcast_ref::<fmt::Error>(), r.is::<fmt::Error>()); *r = "y".to_string().into(); println!("{r} {:?}", r); }
    let mut a: Box<dyn Any> = Box::new(1i32); { let r = &mut a; if let Some(x) = r.downcast_mut::<i32>() { *x += 1; } println!("{:?}", r.downcast_ref::<i32>()); *r = Box::new("s".to_string()); println!("{:?} {}", r.downcast_ref::<String>(), r.is::<i32>()); } println!("{:?}", a.downcast::<String>().ok());
    let k = 10; let mut f: Box<dyn FnMut(i32) -> i32> = Box::new(|x| x + 1); let mut n = 0; println!("{}", call(&mut f, Box::new(move |x| { n += x; n * k }))); println!("{}", f(1)); let mut o: Option<Box<dyn FnOnce() -> String>> = Some(Box::new(|| "p".into())); println!("{}", once(&mut o, Box::new(move || k.to_string())));
    let mut m: HashMap<u8, Box<dyn Fn(u8) -> u8>> = HashMap::new(); m.insert(1, Box::new(|x| x + 1)); *m.get_mut(&1).unwrap() = Box::new(|x| x * 2); *m.entry(2).or_insert_with(|| Box::new(|x| x)) = Box::new(|x| x + 9); println!("{} {}", m[&1](7), (m.get_mut(&2).unwrap())(1)); if let Some(g) = m.get_mut(&1) { let h = std::mem::replace(g, Box::new(|_| 0)); println!("{} {}", h(3), g(3)); }
    let mut s: Box<dyn W> = Box::new(String::new()); { let r = &mut s; write!(r, "{}", 1).unwrap(); r.write_char('c').unwrap(); *r = Box::new(String::from("z")); write!(r, "2").unwrap(); }
    let mut os: Option<Box<dyn Sh>> = None; os.get_or_insert_with(|| 1.0.into()).set(2.0); *os.as_mut().unwrap() = Box::new(R { w: 2.0, h: 2.0 }); os.as_mut().map(|x| x.set(5.0)); show(&os); if let Some(x) = &mut os { *x = 3.0.into(); } show(&os); let t = os.insert(Box::new(C(8.0))); *t = Box::new(R { w: 0.0, h: 1.0 }); t.set(1.0); show(&os); dflt(&mut 5); let mut dd: Box<[u8]> = Box::new([1]); dflt(&mut dd);
    let mut arr: [Box<dyn Sh>; 2] = [1.0.into(), 2.0.into()]; { let [p, q] = &mut arr; std::mem::swap(p, q); *p = Box::new(R { w: 6.0, h: 1.0 }); } show(&arr); let (mut tp, u) = ((1, Box::new(C(1.0)) as Box<dyn Sh>), 3); { let (i, x) = &mut tp; *i += u; *x = Box::new(R { w: 1.0, h: 1.0 }); } show(&tp);
}
