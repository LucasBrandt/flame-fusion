// Traits of the program's own that are called like those behind std's operators, next to impls of those: `n += 1` never means the wrong one.
mod own {
    pub trait Add { fn add(&self, n: i32) -> i32; }
    pub trait AddAssign { fn add_assign(&self) -> i32; }
    pub trait Neg { fn neg(&self) -> i32; }
    pub trait Not { fn not(&self) -> i32; }
    pub trait Deref { fn deref(&self) -> i32; }
    pub trait DerefMut { fn deref_mut(&self) -> i32; }
    pub trait PartialEq { fn eq(&self, n: i32) -> i32; }
    pub trait PartialOrd { fn partial_cmp(&self) -> i32; fn lt(&self) -> i32; }
    pub trait IntoIterator { fn into_iter(&self) -> i32; }
    pub trait Iterator { fn next(&self) -> i32; }
    pub trait IndexMut { fn index_mut(&self) -> i32; }
    pub trait Index { fn index(&self) -> i32; }
    pub trait Drop { fn drop(&self) -> i32; }
    pub trait Display { fn fmt(&self) -> i32; }
    impl Add for super::Num { fn add(&self, n: i32) -> i32 { self.0 * 100 + n } }
    impl AddAssign for super::Num { fn add_assign(&self) -> i32 { self.0 * 100 } }
    impl Neg for super::Num { fn neg(&self) -> i32 { self.0 * 100 } }
    impl Not for super::Num { fn not(&self) -> i32 { self.0 * 100 } }
    impl Deref for super::Num { fn deref(&self) -> i32 { self.0 * 100 } }
    impl DerefMut for super::Num { fn deref_mut(&self) -> i32 { self.0 * 100 } }
    impl PartialEq for super::Num { fn eq(&self, n: i32) -> i32 { self.0 * 100 + n } }
    impl IntoIterator for super::Num { fn into_iter(&self) -> i32 { self.0 * 100 } }
    impl Iterator for super::Num { fn next(&self) -> i32 { self.0 * 100 } }
    impl IndexMut for super::Num { fn index_mut(&self) -> i32 { self.0 * 100 } }
    impl Index for super::Num { fn index(&self) -> i32 { self.0 * 100 } }
    impl Drop for super::Num { fn drop(&self) -> i32 { self.0 * 100 } }
    impl Display for super::Num { fn fmt(&self) -> i32 { self.0 * 100 } }
    impl PartialOrd for super::Num { fn partial_cmp(&self) -> i32 { 1 } fn lt(&self) -> i32 { 2 } }
    pub fn all(n: &super::Num) {
        println!("{} {} {} {} {} {}", n.add(1), n.add_assign(), n.neg(), n.not(), Deref::deref(n), DerefMut::deref_mut(n));
        println!("{} {} {} {} {} {}", PartialEq::eq(n, 1), PartialOrd::partial_cmp(n), PartialOrd::lt(n), IntoIterator::into_iter(n), n.index(), n.index_mut());
        println!("{} {}", Drop::drop(n), Display::fmt(n));
    }
}
pub struct Num(i32);
impl std::ops::Add<i32> for Num { type Output = Num; fn add(self, n: i32) -> Num { Num(self.0 + n) } }
impl std::ops::AddAssign<i32> for Num { fn add_assign(&mut self, n: i32) { self.0 += n } }
impl std::ops::Neg for Num { type Output = Num; fn neg(self) -> Num { Num(-self.0) } }
impl std::ops::Not for Num { type Output = bool; fn not(self) -> bool { self.0 == 0 } }
impl std::ops::Deref for Num { type Target = i32; fn deref(&self) -> &i32 { &self.0 } }
impl std::ops::DerefMut for Num { fn deref_mut(&mut self) -> &mut i32 { &mut self.0 } }
impl std::cmp::PartialEq for Num { fn eq(&self, o: &Num) -> bool { self.0 == o.0 } }
impl std::cmp::PartialEq<i32> for Num { fn eq(&self, o: &i32) -> bool { self.0 == *o } }
impl std::cmp::PartialOrd for Num { fn partial_cmp(&self, o: &Num) -> Option<std::cmp::Ordering> { o.0.partial_cmp(&self.0) } }
impl std::iter::Iterator for Num { type Item = i32; fn next(&mut self) -> Option<i32> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } } }
impl std::ops::Index<usize> for Num { type Output = i32; fn index(&self, _: usize) -> &i32 { &self.0 } }
impl std::ops::IndexMut<usize> for Num { fn index_mut(&mut self, _: usize) -> &mut i32 { &mut self.0 } }
impl std::ops::Drop for Num { fn drop(&mut self) { println!("drop {}", self.0) } }
impl std::fmt::Display for Num { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "<{}>", self.0) } }
struct Bag(Vec<i32>);
impl std::iter::IntoIterator for Bag { type Item = i32; type IntoIter = std::vec::IntoIter<i32>; fn into_iter(self) -> Self::IntoIter { self.0.into_iter() } }
fn main() {
    let mut n = Num(2) + 3;
    n += 1;
    println!("{} {}", n, *n);
    *n += 1;
    println!("{} {}", n[0], n == 7);
    n[1] += 1;
    println!("{} {} {}", n < Num(3), n == Num(8), n);
    own::all(&n);
    println!("{}", !Num(0));
    println!("{}", -Num(1));
    for i in Num(3) { println!("{i}"); }
    for i in Bag(vec![1, 2]) { println!("{i}"); }
    println!("{}", n.0.pow(2));
}
