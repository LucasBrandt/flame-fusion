#[derive(Debug)] struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
#[derive(Clone, Copy, Debug)] struct W<T>(T); #[derive(Clone, Copy, Debug)] enum E<A, B> { L(A), R(B), N } #[derive(Clone, Copy)] struct Grid<T, const N: usize, const F: bool, const C: char> { xs: [T; N] }
struct H<T>(T); impl<T: Copy> Clone for H<T> { fn clone(&self) -> Self { *self } } impl<T: Copy> Copy for H<T> {}
struct P<T>(std::marker::PhantomData<T>, u8); impl<T> Clone for P<T> { fn clone(&self) -> Self { *self } } impl<T> Copy for P<T> {}
fn eat<T>(_: T) {} fn twice(n: i32) -> i32 { n * 2 }
fn main() {
    { let _w = W(D("w")); } { let e: E<D, i32> = E::L(D("e")); eat(e); println!("eaten"); } { let _e: E<i32, D> = E::R(D("r")); let _n: E<D, D> = E::N; }
    { let _g = Grid::<D, 2, true, 'x'> { xs: [D("g1"), D("g2")] }; } { let _h = H(D("h")); println!("in"); } { let _o = Some(W(W(D("deep")))); }
    let g = Grid::<i32, 2, false, 'y'> { xs: [1, 2] }; let mut g2 = g; g2.xs[0] = 9; println!("{} {}", g.xs[0], g2.xs[0]); let h = H(3); let k = h; println!("{} {}", h.0, k.0);
    let mut w = W([1, 2]); let v = w; w.0[0] = 5; println!("{:?} {:?}", w, v); let f = W(twice as fn(i32) -> i32); let f2 = f; println!("{} {}", (f.0)(2), (f2.0)(3)); let c = W(|x: i32| x + 1); let c2 = c; println!("{} {}", (c.0)(1), (c2.0)(2));
    let p: P<String> = P(std::marker::PhantomData, 7); let q = p; println!("{} {}", p.1, q.1); let r = W(&w); let s = r; println!("{:?} {:?}", r, s); let m = E::<W<u8>, &str>::L(W(1)); let n = m; println!("{:?} {:?}", m, n);
    { let a = W(D("moved")); let b = a; println!("{:?}", b); } { let mut a = W(vec![D("v")]); a = W(vec![]); println!("{}", a.0.len()); }
}
