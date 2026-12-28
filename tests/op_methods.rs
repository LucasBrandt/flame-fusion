use std::ops::*;
fn f<T: BitAnd<Output = T> + Copy>(a: T, b: T) -> T { a.bitand(b) }
struct W { n: u8, r: R }
struct R(u32);
static TABLE: [u32; 3] = build(BASE);
const fn build(b: u32) -> [u32; 3] { [b, b + STEP, b + STEP * 2] }
const STEP: u32 = 10;
const BASE: u32 = 1;
fn pick<X: RangeBounds<usize>>(r: X) -> (usize, usize) {
    let a = match r.start_bound() { Bound::Unbounded => 0, Bound::Included(&i) => i, Bound::Excluded(&i) => i.saturating_add(1) };
    let b = match r.end_bound() { Bound::Unbounded => 99, Bound::Included(&i) => i + 1, Bound::Excluded(&i) => i };
    (a, b)
}
fn main() {
    let mut x = 5u8;
    println!("{} {} {}", x.add(3), x.bitor(8), x.shl(2));
    x.add_assign(1); x.bitand_assign(4);
    println!("{} {} {}", x, f(6, 3), 5i32.neg());
    let mut w = W { n: 1, r: R(7) };
    w.n.shl_assign(3); w.r.0.sub_assign(2);
    println!("{} {} {:?}", w.n, w.r.0, TABLE);
    println!("{:?} {:?} {:?} {:?}", pick(..), pick(2..), pick(..=4), pick((Bound::Excluded(1), Bound::Unbounded)));
    println!("{} {}", 2.5f64.mul(2.0), true.bitxor(true));
}
