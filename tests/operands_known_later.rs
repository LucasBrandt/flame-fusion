// `5i64 - q`, and what q is shows only later: an `impl Sub<Wide> for i64` does not make it a Wide.
use std::ops::{Add, AddAssign, Mul, Shl, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Wide(i64);
impl Sub<Wide> for i64 { type Output = Wide; fn sub(self, o: Wide) -> Wide { Wide(self - o.0 * 1000) } }
impl Add<Wide> for i64 { type Output = i64; fn add(self, o: Wide) -> i64 { self + o.0 * 1000 } }
impl Mul<i64> for Wide { type Output = Wide; fn mul(self, o: i64) -> Wide { Wide(self.0 * o + 1) } }
impl AddAssign<Wide> for i64 { fn add_assign(&mut self, o: Wide) { *self += o.0 * 1000 } }
impl Shl<Wide> for i64 { type Output = i64; fn shl(self, o: Wide) -> i64 { self << (o.0 + 1) } }

fn cube(x: i64) -> i64 { x * x * x }

fn last_of(x: i64) -> i64 { x % 10 }

fn main() {
    let (target, y) = (10i64, 3i64);
    let scale = |q| cube((target - q) * 2 + 1);
    println!("{:?}", [scale(y), scale(4)]);

    let wide = |q| (target - q) * 2;
    println!("{:?}", wide(Wide(1)));

    let nested = |q, r| 2 * (target - q) - r;
    println!("{}", nested(y, 1i64));
    let twice = |q, r| { let x = (target - q) + r; last_of(x) };
    println!("{}", twice(1i64, 2i64));

    let mut sum = 1i64;
    let mut add = |q| sum += q;
    add(5i64);
    add(6);
    println!("{}", sum);
    let mut add = |q| sum += q;
    add(Wide(2));
    println!("{}", sum);

    let shift = |n| (target << n) + 1;
    println!("{}", shift(3u8));
    let shift = |n| (target << n) + 1;
    println!("{}", shift(Wide(3)));

    let mut last = None;
    for i in 0..3 {
        if let Some(x) = last { println!("{}", target + x); }
        last = Some(i * y);
    }
    let folded = [1i64, 2, 3].iter().fold(0i64, |a, x| a + x);
    println!("{} {:?}", folded, [y, 2].map(|x| target - x));
    println!("{}", vec![Wide(1), Wide(2)].into_iter().fold(0i64, |a, x| a + x));
}
