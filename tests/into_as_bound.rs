// What a bound says a T turns into decides at once, before any impl of an operator is looked for.
use std::ops::{Add, AddAssign, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Wide<O>(i64, std::marker::PhantomData<O>);
fn wide<O>(x: i64) -> Wide<O> { Wide(x, std::marker::PhantomData) }
impl<O> AddAssign<Wide<O>> for i64 { fn add_assign(&mut self, o: Wide<O>) { *self += o.0 * 1000 } }
impl<O> SubAssign<Wide<O>> for i64 { fn sub_assign(&mut self, o: Wide<O>) { *self -= o.0 * 1000 } }
impl<O> Add<Wide<O>> for i64 { type Output = i64; fn add(self, o: Wide<O>) -> i64 { self + o.0 * 1000 } }
impl<O> From<i64> for Wide<O> { fn from(x: i64) -> Self { wide(x) } }
impl<O> From<Wide<O>> for i64 { fn from(x: Wide<O>) -> i64 { x.0 } }

fn scan<T: Copy + Into<i64> + PartialOrd>(sum: &mut [i64], data: &[T], t: T) -> i64 {
    let mut s = sum[0];
    for &d in data.iter().take_while(|&d| *d <= t) { s -= d.into(); }
    for &d in data.iter().rev().take_while(|&d| *d > t) { s += d.into(); }
    sum[0] = s;
    s += Into::into(t);
    let c = data[0];
    (s + c.into() + 1) >> 1
}

fn to_wide<T: Copy + Into<Wide<u8>>>(t: T) -> i64 { let mut s = 1i64; s += t.into(); s + t.into() }

fn shown(w: Wide<()>) -> String { format!("{:?}", w.0) }
fn both<T: Copy + Into<i64> + Into<Wide<()>>>(t: T) -> (String, i64) {
    let x = t.into();
    let y = t.into();
    let more = 1 + 2 == 3;
    (shown(x), if more { y } else { 0 })
}

trait Num: Copy + Into<f64> { fn twice(self) -> f64 { let x = self.into(); x * 2.0 } }
impl Num for f32 {}
impl Num for u8 {}

fn main() {
    let mut a = [10i64, 2];
    println!("{} {:?}", scan(&mut a, &[1i16, 2, 3], 2), a);
    println!("{} {:?}", scan(&mut a, &[1i64, 2, 3], 2), a);
    println!("{} {:?}", scan(&mut a, &[wide::<u8>(1).0, 7], 2), a);
    println!("{} {}", to_wide(7i64), to_wide(wide(2)));
    println!("{:?}", both(5i64));
    println!("{} {}", 1.5f32.twice(), 4u8.twice());
    let mut x = 5i64;
    x -= wide::<()>(3);
    println!("{}", x);
}
