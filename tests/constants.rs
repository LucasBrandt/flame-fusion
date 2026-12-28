use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
const Z: AtomicUsize = AtomicUsize::new(5);
const V: Vec<i32> = Vec::new();
const C: Cell<i32> = Cell::new(1);
const ARR: [i32; 3] = [1, 2, 3];
struct P { n: i32 }
const PP: P = P { n: 4 };
static ID: AtomicUsize = Z;
fn main() {
    let a = Z;
    a.fetch_add(1, Ordering::SeqCst);
    println!("{} {}", a.load(Ordering::SeqCst), Z.load(Ordering::SeqCst));
    let mut v = V;
    v.push(1);
    println!("{:?} {:?}", v, V);
    C.set(9);
    println!("{}", C.get());
    let mut x = ARR;
    x[0] = 7;
    println!("{:?} {:?}", x, ARR);
    let mut p = PP;
    p.n += 1;
    println!("{} {}", p.n, PP.n);
    ID.fetch_add(1, Ordering::SeqCst);
    println!("{} {}", ID.load(Ordering::SeqCst), Z.load(Ordering::SeqCst));
    let many = [V; 2];
    let mut m2 = many;
    m2[0].push(3);
    println!("{:?}", m2);
    Z.fetch_add(3, Ordering::SeqCst);
    println!("{}", Z.load(Ordering::SeqCst));
}
