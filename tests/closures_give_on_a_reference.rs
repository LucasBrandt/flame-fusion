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
    // Nor is one gone that gives on a closure that can be copied; one that gives on a closure with a `&mut` is.
    let d = D(5);
    let (three, mut four) = (3, |a: i32| a + 4);
    let mut five = |a: i32| a + three;
    let mut f = Some(move || { let g = move || four(five(1)); g() + d.0 });
    println!("{}", f.take().unwrap()());
    let d = D(6);
    let mut n = 0;
    let mut count = |a: i32| { n += a; n };
    let f = Some(move || { let mut g = move || count(2); g(); g() + d.0 });
    println!("{}", f.unwrap()());
    println!("{n}");
}
