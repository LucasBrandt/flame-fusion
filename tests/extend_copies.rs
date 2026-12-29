// extend() with references copies, also in programs where drops or panics can be noticed.
use std::collections::*;
struct D;
impl Drop for D { fn drop(&mut self) { println!("drop"); } }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct P { x: i32, a: [i32; 2] }
fn main() {
    let _d = D;
    let p = vec![P { x: 1, a: [1, 1] }, P { x: 2, a: [2, 2] }];
    let mut v: Vec<P> = Vec::new();
    v.extend(p.iter().filter(|q| q.x > 0));
    v.extend(&p);
    v.extend(p.iter().map(|q| { if q.x > 5 { panic!() } q }));
    let mut d: VecDeque<P> = VecDeque::new();
    d.extend(p.iter().inspect(|q| assert!(q.x > 0)));
    v[0].x = 10;
    v[2].a[0] = 20;
    v[5].a[1] = 30;
    d[0].x = 40;
    println!("{p:?}\n{v:?}\n{d:?}");
    let mut s: HashSet<P> = HashSet::new();
    s.extend(p.iter().filter(|q| q.x > 1));
    println!("{s:?} {}", std::panic::catch_unwind(|| ()).is_ok());
}
