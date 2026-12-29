// Methods a trait writes itself, on a type whose parameter only the trait's argument tells.
use std::ops::{Sub, Neg, Add}; use std::collections::HashMap;
trait Zero: Sized { fn zero() -> Self; } impl Zero for i32 { fn zero() -> i32 { 0 } } impl Zero for isize { fn zero() -> isize { 0 } }
trait Signed: Sized + Neg<Output = Self> + Sub<Output = Self> + Add<Output = Self> { } impl Signed for i32 {} impl Signed for isize {}
struct Common<C> { total: C, size: usize }
trait Karp<C: Copy + Zero + Signed + Ord> { fn new(size: usize) -> Self where Self: Sized; fn common(&self) -> &Common<C>; fn common_mut(&mut self) -> &mut Common<C>; fn size(&self) -> usize { self.common().size } fn total(&self) -> C { self.common().total }
  fn flows(&self) -> Vec<((usize, usize), C)>;
  fn cancel(&mut self, c: C) { self.common_mut().total = self.common().total - c; } fn aug(&mut self) -> (Vec<((usize, usize), C)>, C) { self.cancel(C::zero()); if self.total() > Zero::zero() { (self.flows(), self.total()) } else { (Vec::new(), self.total()) } } }
struct Dense<C> { common: Common<C> } struct Sparse<C> { common: Common<C> }
impl<C: Copy + Zero + Signed + Ord> Karp<C> for Dense<C> { fn new(size: usize) -> Self { Dense { common: Common { total: C::zero(), size } } } fn common(&self) -> &Common<C> { &self.common } fn common_mut(&mut self) -> &mut Common<C> { &mut self.common } fn flows(&self) -> Vec<((usize, usize), C)> { vec![((0, 1), self.common.total)] } }
impl<C: Copy + Zero + Signed + Ord> Karp<C> for Sparse<C> { fn new(size: usize) -> Self { Sparse { common: Common { total: C::zero(), size } } } fn common(&self) -> &Common<C> { &self.common } fn common_mut(&mut self) -> &mut Common<C> { &mut self.common } fn flows(&self) -> Vec<((usize, usize), C)> { vec![] } }
fn run<C, E: Karp<C>>(n: usize, x: C) -> C where C: Copy + Zero + Signed + Ord { let mut e = E::new(n); e.cancel(-x); let r = e.aug(); println!("{} {}", e.size(), r.0.len()); r.1 }
fn main() { println!("{} {}", run::<_, Dense<_>>(3, 5i32), run::<i32, Sparse<i32>>(2, 6)); println!("{}", run::<_, Dense<isize>>(1, 7)); let mut d = Dense::<isize>::new(4); d.cancel(1); println!("{}", d.total()); let mut b = Sparse::new(4); b.cancel(1i32); println!("{}", b.common().total); let _: HashMap<u8, u8> = HashMap::new(); }
