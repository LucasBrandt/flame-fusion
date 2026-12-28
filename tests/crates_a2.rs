struct P(i32);
trait Mk: Sized { fn mk(i: i32) -> Result<Self, String>; }
impl Mk for P { fn mk(i: i32) -> Result<Self, String> { if i > 0 { Ok(P(i)) } else { Err("neg".into()) } } }
impl<T: Mk> Mk for Box<T> { fn mk(i: i32) -> Result<Self, String> { mk2(i).map(Box::new) } }
fn mk2<T: Mk>(i: i32) -> Result<T, String> { T::mk(i) }
struct R { end: Option<Box<P>> }
fn main() { let b: Result<Box<P>, _> = mk2(3); println!("{}", b.unwrap().0); let rhs = Some(P(4)); let r = R { end: rhs.map(Box::new) }; println!("{}", r.end.unwrap().0); let v: Vec<Box<i32>> = vec![1, 2].into_iter().map(Box::new).collect(); println!("{:?}", v); }
