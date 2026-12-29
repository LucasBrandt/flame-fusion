// Operators with several impls whose arguments are the type's own parameter, or the type again; numbers not yet settled.
use std::ops::*;
#[derive(Debug, Clone, Copy, PartialEq)] struct V2<T> { x: T, y: T }
#[derive(Debug, Clone, Copy, PartialEq)] struct M2<T>([[T; 2]; 2]);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] struct Deg<T>(T);
impl<T: Copy + Mul<Output = T>> Mul<T> for V2<T> { type Output = V2<T>; fn mul(self, k: T) -> V2<T> { V2 { x: self.x * k, y: self.y * k } } }
impl<T: Copy + Mul<Output = T> + Add<Output = T>> Mul for V2<T> { type Output = T; fn mul(self, o: V2<T>) -> T { self.x * o.x + self.y * o.y } }
impl<T: Copy + Mul<Output = T>> Mul<&T> for &V2<T> { type Output = V2<T>; fn mul(self, k: &T) -> V2<T> { V2 { x: self.x * *k, y: self.y * *k } } }
impl Mul<V2<f64>> for f64 { type Output = V2<f64>; fn mul(self, v: V2<f64>) -> V2<f64> { v * self } }
impl Mul<V2<i32>> for i32 { type Output = V2<i32>; fn mul(self, v: V2<i32>) -> V2<i32> { v * self } }
impl<T: Copy + MulAssign> MulAssign<T> for V2<T> { fn mul_assign(&mut self, k: T) { self.x *= k; self.y *= k; } }
impl<T: Copy + MulAssign> MulAssign for V2<T> { fn mul_assign(&mut self, o: Self) { self.x *= o.x; self.y *= o.y; } }
impl<T: Copy + Add<Output = T>> Add<T> for V2<T> { type Output = V2<T>; fn add(self, k: T) -> V2<T> { V2 { x: self.x + k, y: self.y + k } } }
impl<T: Copy + Add<Output = T>> Add for V2<T> { type Output = V2<T>; fn add(self, o: V2<T>) -> V2<T> { V2 { x: self.x + o.x, y: self.y + o.y } } }
impl<T: Copy + Add<Output = T>> Add<(T, T)> for V2<T> { type Output = V2<T>; fn add(self, o: (T, T)) -> V2<T> { V2 { x: self.x + o.0, y: self.y + o.1 } } }
impl<T: Copy + Add<Output = T>> Add<[T; 2]> for V2<T> { type Output = V2<T>; fn add(self, o: [T; 2]) -> V2<T> { self + (o[0], o[1]) } }
impl<T: Copy + Mul<Output = T> + Add<Output = T>> Mul<T> for M2<T> { type Output = M2<T>; fn mul(self, k: T) -> M2<T> { M2(self.0.map(|r| r.map(|x| x * k))) } }
impl<T: Copy + Mul<Output = T> + Add<Output = T>> Mul<V2<T>> for M2<T> { type Output = V2<T>; fn mul(self, v: V2<T>) -> V2<T> { let [a, b] = self.0; V2 { x: V2 { x: a[0], y: a[1] } * v, y: V2 { x: b[0], y: b[1] } * v } } }
impl<T: Copy + Mul<Output = T> + Add<Output = T>> Mul for M2<T> { type Output = M2<T>; fn mul(self, o: M2<T>) -> M2<T> { let c = |i: usize| self * V2 { x: o.0[0][i], y: o.0[1][i] }; let (p, q) = (c(0), c(1)); M2([[p.x, q.x], [p.y, q.y]]) } }
impl<T: Div<Output = T>> Div<T> for Deg<T> { type Output = Deg<T>; fn div(self, k: T) -> Deg<T> { Deg(self.0 / k) } }
impl<T: Div<Output = T>> Div for Deg<T> { type Output = T; fn div(self, o: Deg<T>) -> T { self.0 / o.0 } }
impl<T: PartialEq> PartialEq<T> for Deg<T> { fn eq(&self, o: &T) -> bool { println!("inner"); self.0 == *o } }
impl<T: Copy> Index<usize> for V2<T> { type Output = T; fn index(&self, i: usize) -> &T { [&self.x, &self.y][i] } }
impl<T: Copy> Index<char> for V2<T> { type Output = T; fn index(&self, c: char) -> &T { if c == 'x' { &self.x } else { &self.y } } }
impl<T: Neg<Output = T>> Neg for V2<T> { type Output = V2<T>; fn neg(self) -> V2<T> { V2 { x: -self.x, y: -self.y } } }
trait Scale<K> { type Out; fn scale(&self, k: K) -> Self::Out; }
impl<T: Copy + Mul<Output = T>> Scale<T> for V2<T> { type Out = V2<T>; fn scale(&self, k: T) -> V2<T> { *self * k } }
impl<T: Copy + Mul<Output = T> + Add<Output = T>> Scale<V2<T>> for V2<T> { type Out = T; fn scale(&self, k: V2<T>) -> T { *self * k } }
fn lerp<T>(a: V2<T>, b: V2<T>, t: T) -> V2<T> where T: Copy + Mul<Output = T> + Add<Output = T> + Sub<Output = T> + Neg<Output = T> { a + (b + -a) * t }
fn main() {
    let (a, b) = (V2 { x: 1.0, y: 2.0 }, V2 { x: 3.0, y: 4.0 });
    println!("{:?} {:?} {:?} {:?}", a * b, a * 2.0, 2.0 * a, &a * &0.5);
    println!("{:?} {:?} {:?} {:?}", a + b, a + 1.0, a + (1.0, 2.0), a + [0.5, 0.25]);
    let mut c = a; c *= 3.0; c *= b; println!("{c:?} {} {}", c[0], c['y']);
    let (i, j) = (V2 { x: 1, y: 2 }, V2 { x: 3, y: 4 }); println!("{:?} {:?} {:?} {:?}", i * j, i * 5, 5 * i, i + j + 1 + (1, 1)); println!("{}", i * j + 1);
    let r = M2([[0, -1], [1, 0]]); println!("{:?} {:?} {:?}", r * i, r * 2, r * r); println!("{:?}", r * r * r * r == M2([[1, 0], [0, 1]]));
    let s = [a, b, c].iter().fold(V2 { x: 0.0, y: 0.0 }, |s, &v| s + v * 0.5); println!("{s:?}");
    println!("{} {:?} {} {}", Deg(90.0) / Deg(45.0), Deg(90.0) / 2.0, Deg(1) == 1, Deg(1) == Deg(2));
    println!("{:?} {:?}", a.scale(2.0), a.scale(b)); println!("{:?}", lerp(a, b, 0.25));
    let total: f64 = [a, b].iter().map(|&v| v * v).sum(); println!("{total}");
    println!("{:?}", (0..3).map(|k| V2 { x: k, y: k + 1 } * V2 { x: 2, y: 1 }).collect::<Vec<u8>>());
}
