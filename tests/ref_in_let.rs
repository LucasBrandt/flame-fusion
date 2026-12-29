struct D(i32); impl Drop for D { fn drop(&mut self) { println!("d{}", self.0); } }
struct T { t: (Vec<D>, Vec<i32>, D) }
impl T { fn sizes(&self) -> (usize, usize, i32) { let (ref a, ref b, ref c) = self.t; (a.len(), b.len(), c.0) } fn grow(&mut self) { let (ref mut a, ref mut b, _) = self.t; a.push(D(9)); b.push(1); } fn mixed(&self) -> i32 { let (_, _, D(ref n)) = self.t; *n } }
fn main() { let mut t = T { t: (vec![D(1)], vec![], D(3)) }; t.grow(); println!("{:?} {:?}", t.sizes(), t.sizes()); println!("{}", t.mixed()); let x = (D(5), 6); let (ref d, n) = x; println!("{} {n}", d.0); println!("{}", x.0.0); let T { t: (ref v, ..) } = t; println!("{}", v.len()); }
