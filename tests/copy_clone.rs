use std::cell::Cell;
thread_local! { static N: Cell<u32> = Cell::new(0); }
struct P<T> { x: u32, t: std::marker::PhantomData<T> }
impl<T> Copy for P<T> {}
impl<T> Clone for P<T> { fn clone(&self) -> Self { N.with(|n| n.set(n.get() + 1)); *self } }
#[derive(Clone)] struct Q { p: P<String>, n: u8 }
fn main() {
    let a: P<String> = P { x: 1, t: std::marker::PhantomData };
    let mut b = a; b.x = 2;
    let mut c = a.clone(); c.x = 3;
    println!("{} {} {} {}", a.x, b.x, c.x, N.with(|n| n.get()));
    let q = Q { p: a, n: 1 }; let mut r = q.clone(); r.p.x = 9; r.n = 2;
    println!("{} {} {} {}", q.p.x, r.p.x, q.n, N.with(|n| n.get()));
    let v = vec![a, b]; let w = v.clone();
    println!("{} {}", w[1].x, N.with(|n| n.get()));
    let o = Some(a); let u = o.clone(); println!("{} {}", u.unwrap().x, N.with(|n| n.get()));
}
