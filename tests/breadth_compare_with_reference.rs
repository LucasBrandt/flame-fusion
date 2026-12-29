#[derive(Clone, Debug, PartialEq, PartialOrd)]
struct H { a: String }
impl PartialEq<&H> for H { fn eq(&self, o: &&H) -> bool { print!("r "); *self == **o } }
impl PartialEq<H> for &H { fn eq(&self, o: &H) -> bool { print!("l "); *o == *self } }
impl PartialOrd<&H> for H { fn partial_cmp(&self, o: &&H) -> Option<std::cmp::Ordering> { print!("o "); self.partial_cmp(*o) } }
#[derive(Clone, Copy, Debug, PartialEq)] enum E { A, B(i32) }
impl PartialEq<&E> for E { fn eq(&self, o: &&E) -> bool { print!("e "); *self == **o } }
fn main() { let (x, y) = (H { a: "x".into() }, H { a: "x".into() }); println!("{}", x == y); println!("{}", x == &y); println!("{}", &x == y); println!("{}", &x == &y); println!("{}", x < &y);
 println!("{} {} {}", E::B(1) == E::B(1), E::A == &E::A, vec![x.clone()] == vec![y]); println!("{}", [x].contains(&H { a: "x".into() })); }
