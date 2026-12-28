use std::ops::*;
struct M(Vec<i32>); struct V(i32);
impl Index<usize> for Box<M> { type Output = i32; fn index(&self, i: usize) -> &i32 { println!("box index"); &self.0[i + 1] } } impl IndexMut<usize> for Box<M> { fn index_mut(&mut self, i: usize) -> &mut i32 { println!("box index_mut"); &mut self.0[i + 1] } }
impl Index<usize> for M { type Output = i32; fn index(&self, i: usize) -> &i32 { println!("index"); &self.0[i] } }
impl Add<i32> for Box<V> { type Output = i32; fn add(self, o: i32) -> i32 { self.0 + o } } impl Neg for Box<V> { type Output = i32; fn neg(self) -> i32 { -self.0 } } impl AddAssign<i32> for Box<V> { fn add_assign(&mut self, o: i32) { println!("box +="); self.0 += o } }
fn g<T: Index<usize, Output = i32>>(t: &T) -> i32 { t[0] }
fn main() { let mut b = Box::new(M(vec![1, 2, 3])); println!("{}", b[0]); b[0] += 5; b[1] = 9; println!("{} {:?}", b[0], b.0); println!("{} {}", (*b)[0], g(&b)); println!("{}", g(&*b));  let mut v = Box::new(V(4)); v += 3; println!("{} {}", Box::new(V(1)) + 2, -v); let p = &mut b[1]; *p += 1; println!("{:?}", b.0); let w = std::sync::Arc::new(M(vec![7])); println!("{}", w[0]); }
