use std::ops::{RangeBounds, RangeFrom, Range, Div, RangeInclusive};
trait NR<I> { fn contains(&self, i: &I) -> bool; fn half(&self, n: I) -> I; }
impl NR<usize> for RangeFrom<usize> { fn contains(&self, i: &usize) -> bool { RangeBounds::contains(self, i) } fn half(&self, n: usize) -> usize { (n + self.start).div(2) } }
impl NR<usize> for Range<usize> { fn contains(&self, i: &usize) -> bool { RangeBounds::contains(self, i) } fn half(&self, n: usize) -> usize { n.div(self.end) } }
impl NR<usize> for RangeInclusive<usize> { fn contains(&self, i: &usize) -> bool { !RangeInclusive::contains(self, i) } fn half(&self, n: usize) -> usize { n.div(self.end()) } }
fn t<R: NR<usize>>(r: R) { println!("{} {} {}", r.contains(&2), r.contains(&5), r.half(9)); }
fn main() { more(); t(2..); t(0..3); t(3..=5); }
trait Odd { fn contains(&self, i: &i32) -> bool; } impl Odd for RangeFrom<i32> { fn contains(&self, _: &i32) -> bool { false } } impl Odd for std::ops::RangeTo<i32> { fn contains(&self, _: &i32) -> bool { true } }
pub fn more() { println!("{} {} {}", (2..).contains(&3), (..3).contains(&7), Odd::contains(&(2..), &3)); }
