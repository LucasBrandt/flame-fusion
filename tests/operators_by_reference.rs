// Operators of std's types with M, &M and &mut M, each its own.
use std::cmp::Ordering;
struct M(i32);
impl PartialEq<M> for i32 { fn eq(&self, o: &M) -> bool { print!("M "); *self == o.0 } }
impl PartialEq<&M> for i32 { fn eq(&self, o: &&M) -> bool { print!("&M "); *self == o.0 } }
impl PartialEq<&mut M> for i32 { fn eq(&self, o: &&mut M) -> bool { print!("&mut M "); *self == o.0 } }
impl PartialOrd<M> for i32 { fn partial_cmp(&self, o: &M) -> Option<Ordering> { print!("M "); self.partial_cmp(&o.0) } }
impl PartialOrd<&M> for i32 { fn partial_cmp(&self, o: &&M) -> Option<Ordering> { print!("&M "); self.partial_cmp(&o.0) } }
impl PartialEq<M> for str { fn eq(&self, o: &M) -> bool { print!("str M "); self.len() == o.0 as usize } }
impl PartialEq<&M> for str { fn eq(&self, o: &&M) -> bool { print!("str &M "); self.len() == o.0 as usize } }
impl PartialEq<M> for &str { fn eq(&self, o: &M) -> bool { print!("&str M "); self.len() == o.0 as usize } }
impl std::ops::Add<M> for i32 { type Output = i32; fn add(self, o: M) -> i32 { print!("+M "); self + o.0 } }
impl std::ops::Add<&M> for i32 { type Output = i32; fn add(self, o: &M) -> i32 { print!("+&M "); self + o.0 } }
impl std::ops::AddAssign<M> for M { fn add_assign(&mut self, o: M) { print!("+=M "); self.0 += o.0 } }
impl std::ops::AddAssign<&M> for M { fn add_assign(&mut self, o: &M) { print!("+=&M "); self.0 += o.0 } }
fn main() {
    more();
    dogs();
    let mut m = M(3);
    println!("{} {} {}", 3 == m, 3 == &m, &3 == &m);
    println!("{}", 3 == &mut m);
    println!("{} {}", 3 < m, 3 >= &m);
    println!("{} {} {}", "abc" == m, *"abc" == m, *"abc" == &m);
    println!("{} {}", 3 + &m, 3 + M(4));
    m += &M(1); m += M(2);
    println!("{} {}", m.0, 3 != &m);
}
struct V(f64);
impl std::ops::Mul<V> for f64 { type Output = f64; fn mul(self, o: V) -> f64 { print!("*V "); self * o.0 } }
impl std::ops::Mul<&V> for f64 { type Output = f64; fn mul(self, o: &V) -> f64 { print!("*&V "); self * o.0 } }
impl std::ops::Mul<&V> for &f64 { type Output = f64; fn mul(self, o: &V) -> f64 { print!("&*&V "); self * o.0 } }
impl std::ops::Mul<f64> for V { type Output = f64; fn mul(self, o: f64) -> f64 { print!("V* "); self.0 * o } }
impl std::ops::Mul<f64> for &V { type Output = f64; fn mul(self, o: f64) -> f64 { print!("&V* "); self.0 * o } }
impl std::ops::Mul<&f64> for &V { type Output = f64; fn mul(self, o: &f64) -> f64 { print!("&V*& "); self.0 * o } }
impl std::ops::Neg for V { type Output = f64; fn neg(self) -> f64 { print!("-V "); -self.0 } }
impl std::ops::Neg for &V { type Output = f64; fn neg(self) -> f64 { print!("-&V "); -self.0 } }
impl std::ops::Shl<&V> for &str { type Output = usize; fn shl(self, _: &V) -> usize { print!("<<&V "); self.len() } }
impl std::ops::Shl<V> for &str { type Output = usize; fn shl(self, _: V) -> usize { print!("<<V "); self.len() } }
#[allow(dead_code)]
fn more() {
    let v = V(2.0); let x = 1.5f64;
    println!("{} {} {}", 2.0 * &v, x * &v, &x * &v);
    println!("{} {} {}", &v * 2.0, &v * &2.0, &v * x);
    println!("{} {}", -&v, "ab" << &v);
    println!("{} {}", "ab" << V(1.0), 2.0 * V(1.0));
    println!("{} {}", V(1.0) * 3.0, -v);
}
struct Dog(i32);
impl PartialEq<()> for Dog { fn eq(&self, _: &()) -> bool { println!("Dog ()"); true } }
impl PartialEq<()> for &Dog { fn eq(&self, _: &()) -> bool { println!("&Dog ()"); true } }
impl PartialEq<Dog> for () { fn eq(&self, _: &Dog) -> bool { println!("() Dog"); true } }
impl PartialEq<&Dog> for () { fn eq(&self, _: &&Dog) -> bool { println!("() &Dog"); true } }
impl PartialEq<Dog> for &Dog { fn eq(&self, _: &Dog) -> bool { println!("&Dog Dog"); true } }
fn dogs() { let d = Dog(1); println!("{} {} {} {} {}", d == (), &d == (), () == d, () == &d, &d == d); }
