trait Sh { fn n(&self) -> i32; } struct A(i32); struct B(i32); impl Sh for A { fn n(&self) -> i32 { self.0 } } impl Sh for B { fn n(&self) -> i32 { self.0 } }
impl From<i32> for A { fn from(x: i32) -> A { A(x) } } impl From<B> for A { fn from(x: B) -> A { A(x.0) } }
trait S2 { fn n(&self) -> i32; } impl S2 for i32 { fn n(&self) -> i32 { 3 } } impl S2 for A { fn n(&self) -> i32 { 4 } }
fn main() { z();
    let b: Box<dyn Sh> = Box::new(Into::<A>::into(5)); println!("{}", b.n());
    let b: Box<dyn Sh> = Box::new(Into::<A>::into(B(6))); println!("{}", b.n());
    let b: Box<dyn S2> = Box::new(Into::<A>::into(B(6))); println!("{}", b.n());
    let b: Box<dyn S2> = Box::new(<B as Into<A>>::into(B(6))); println!("{}", b.n());
    let b: Box<dyn S2> = Box::new({ let a: A = B(6).into(); a }); println!("{}", b.n());
    let b: Box<dyn S2> = Box::new(TryInto::<A>::try_into(B(6)).unwrap()); println!("{}", b.n());
    let b: std::rc::Rc<dyn S2> = std::rc::Rc::new(Into::<A>::into(B(6))); println!("{}", b.n());
}
fn m(c: bool) -> impl S2 { if c { let a = A(1); a } else { A(2) } }
fn m2(c: i32) -> Box<dyn S2> { match c { 0 => Box::new(match c { 0 => { let a = A(1); a } _ => A(2) }), 1 => { let b = Box::new(if c == 1 { 5 } else { 6 }); b } _ => Box::new({ let v: A = 5.into(); v }) } }
#[allow(unused)] pub fn z() { println!("{} {} {}", m(true).n(), m2(0).n(), m2(1).n()); let f: Box<dyn Fn(i32) -> i32> = Box::new({ let y = 1; move |a| a + y }); println!("{}", f(1)); let r: &dyn S2 = &{ let a = A(3); a }; println!("{}", r.n()); }
