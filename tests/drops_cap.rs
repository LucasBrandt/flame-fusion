struct D(&'static str);
impl Drop for D { fn drop(&mut self) { print!("-{} ", self.0); } }
struct P { a: D, b: D, n: i32, v: Vec<i32>, q: Q }
struct Q { x: D, y: D }
struct Z { d: D, k: i32 }
impl Drop for Z { fn drop(&mut self) { print!("-Z{} ", self.k); } }
fn p() -> P { P { a: D("a"), b: D("b"), n: 1, v: vec![1], q: Q { x: D("x"), y: D("y") } } }
impl P { fn job(self) -> impl FnOnce() -> usize { move || { let _k = &self.a; self.v.len() } } }
fn main() {
    let mut s = p();
    let mut f = move || { s.n += 1; s.v.push(s.n); let _x = &s.q.x; s.v.len() };
    println!("{} {}", f(), f()); drop(f); println!("| {}", s.n);
    drop(s.q.y); println!("|");
    drop(s.a); println!("|");
    let z = Z { d: D("zd"), k: 3 };
    { let g = move || { let _ = &z.d; }; g(); println!("g"); }
    println!("|");
    println!("{}", p().job()()); println!("|");
    let b = Box::new((D("b0"), D("b1")));
    { let g = move || { let _ = &b.0; }; g(); print!("h "); }
    println!("|");
    let t = (D("t0"), 5, D("t2"));
    let h = || { let _u = t.0; t.1 };
    print!("{} ", h()); println!("| {}", t.1);
    let e = (String::from("e"), vec![1]);
    let w = move || e.0.len(); println!("{} {:?}", w(), e.1);
    println!("end");
}
