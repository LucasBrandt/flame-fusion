use std::fmt::Debug; use std::rc::Rc; use std::borrow::Cow;
trait Sh: Debug { fn a(&self) -> f64; } #[derive(Debug, Clone)] struct C(f64); impl Sh for C { fn a(&self) -> f64 { self.0 } }
impl From<f64> for Box<dyn Sh> { fn from(x: f64) -> Self { Box::new(C(x)) } }
#[derive(Debug)] struct M(u8); impl From<u8> for Box<M> { fn from(x: u8) -> Self { Box::new(M(x + 1)) } }
struct P(Box<M>); fn conv<T, U: From<T>>(t: T) -> U { U::from(t) }
fn main() {
    let s: Box<str> = Box::from("ab"); println!("{s:?}"); println!("{:?}", Box::<str>::from("x".to_string())); let v: Box<[u8]> = Box::from(vec![1, 2]); println!("{v:?}"); println!("{:?}", Box::<[i32]>::from([1, 2, 3])); println!("{:?}", Box::<[i32]>::from(&[4, 5][..]));
    println!("{:?}", Box::<[u8]>::from(Box::<str>::from("hi"))); println!("{:?}", Box::<str>::from(Cow::Borrowed("cow"))); let e: Box<dyn std::error::Error> = Box::from("bad"); println!("{e:?} {e}"); println!("{}", Box::<dyn std::error::Error + Send + Sync>::from("w".to_string()));
    println!("{:?}", Box::from(5)); println!("{:?}", Box::from(M(7))); let b: Box<M> = Box::from(Box::new(M(8))); println!("{b:?}"); let d: Box<dyn Sh> = Box::from(Box::from(2.5) as Box<dyn Sh>); println!("{d:?}"); println!("{:?}", P(Box::from(1)).0);
    println!("{:?} {:?}", conv::<u8, Box<M>>(1), conv::<M, Box<M>>(M(1))); println!("{:?}", conv::<f64, Box<dyn Sh>>(1.5)); println!("{:?}", conv::<Box<M>, Box<M>>(Box::new(M(3)))); let r: Rc<M> = Rc::from(Box::<M>::from(1)); println!("{r:?}");
    println!("{:?}", [1u8, 2].into_iter().map(Box::<M>::from).collect::<Vec<_>>()); println!("{:?}", ["a", "b"].map(Box::<str>::from)); println!("{:?}", Some(M(1)).map(Box::<M>::from)); let mut x: Box<dyn Sh> = 1.0.into(); { let r = &mut x; *r = Box::from(3.5); println!("{r:?} {}", r.a()); *r = Box::new(C(1.0)); } println!("{x:?}");
}
