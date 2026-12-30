struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn g<F: FnMut(i32)>(mut f: F) { f(1); println!("g") }
fn h(f: &mut dyn FnMut(i32)) { f(1); println!("h") }
struct H<F>{f: F} impl<F: FnMut(i32)> H<F> { fn go(&mut self) { (self.f)(4) } }
fn main() {
    let q = D(9); let mut f = move |x| { let q = &q; println!("{x} {}", q.0) }; g(&mut f); g(&f); h(&mut f);
    { let mut h = H { f: &mut f }; h.go(); println!("H"); }
    { let mut o = Some(&mut f); if let Some(f) = &mut o { f(5); } println!("O"); }
    { let r = &mut f; r(6); println!("r"); g(r); }
    { let mut b: Box<dyn FnMut(i32) + '_> = Box::new(&mut f); b(7); println!("b"); }
    (1..3).for_each(&mut f); println!("fe");
    { let v = vec![&f, &f]; for f in v { f(8); } println!("v"); }
    { let r = &f; let s = r; s(9); drop(r); println!("s"); }
    println!("still"); f(2);
}
