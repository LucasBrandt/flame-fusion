// An operator, and another trait with a method by its name.
use std::ops::*;
#[derive(Clone, Copy, Debug)] struct Q<T>(T); impl<T: Add<Output = T>> Add for Q<T> { type Output = Q<T>; fn add(self, o: Q<T>) -> Q<T> { Q(self.0 + o.0) } } impl<T: AddAssign> AddAssign for Q<T> { fn add_assign(&mut self, o: Q<T>) { self.0 += o.0 } } impl Not for Q<i32> { type Output = i32; fn not(self) -> i32 { !self.0 } }
impl Mul<i32> for &Q<i32> { type Output = i32; fn mul(self, x: i32) -> i32 { self.0 * x } }
trait Has { fn add(&self, x: i32) -> u8 { 9 } fn add_assign(&mut self, x: i32) -> u8 { 8 } fn not(&self) -> u8 { 7 } fn mul(&self, x: i32) -> u8 { 6 } } impl<T: Copy> Has for Q<T> { fn add(&self, x: i32) -> u8 { 3 } fn not(&self) -> u8 { 2 } fn mul(&self, x: i32) -> u8 { 1 } }
fn main() { let mut a = Q(4); println!("{:?} {} {}", a + Q(1), !a, &a * 3); a += Q(2); println!("{:?} {} {}", a, Has::add(&a, 1), Has::not(&a)); println!("{}", Has::add_assign(&mut a, 1)); println!("{}", Has::mul(&a, 1)); }
