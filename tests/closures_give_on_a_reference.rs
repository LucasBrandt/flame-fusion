// A closure that gives a `&mut` on to another one runs once, and what else it holds ends with that.
struct D(i32);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn once(f: impl FnOnce(i32) -> i32) -> i32 { let r = f(1); println!("ran"); r }
fn main() {
    let (mut n, d) = (1, D(1));
    let r = &mut n;
    let f = move |a: i32| { let mut g = move || *r += a; g(); g(); d.0 };
    println!("{}", f(4));
    println!("n {n}");
    // One that only uses it can run again.
    let (mut s, d) = (String::new(), D(2));
    let r = &mut s;
    let mut f = move |a: i32| { r.push('x'); let q = &mut *r; q.push('y'); r.len() as i32 + a + d.0 };
    println!("{} {}", f(1), f(2));
    drop(f);
    println!("s {s}");
    let (mut v, d) = (vec![1], D(3));
    let r = &mut v;
    println!("{}", once(move |a| { let g: Box<dyn FnOnce() + '_> = Box::new(move || r.push(a)); g(); d.0 }));
    let (mut v2, d) = (vec![1], D(4));
    let r = &mut v2;
    let f = move || { let g = async move { r.push(2); }; drop(g); d.0 };
    println!("{}", f());
    println!("{v:?} {v2:?}");
}
