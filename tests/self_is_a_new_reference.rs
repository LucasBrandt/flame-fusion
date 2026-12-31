#![allow(warnings)]
// A method that takes `self`, which is a reference that is made for the call: it has nothing of what it is called on, neither in a closure nor
// where a raw pointer has rustc's idea of what is empty matter (src/leaks.rs). And selves of which parts are taken, with such a pointer.
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
trait N { fn n(self) -> usize; }
impl N for &Vec<D> { fn n(self) -> usize { self.len() } }
impl N for &mut D { fn n(self) -> usize { self.0 = "changed"; 1 } }
impl N for &Option<D> { fn n(self) -> usize { self.iter().count() } }
struct S { ds: Vec<D>, d: D, o: Option<D> }
fn s() -> S { S { ds: vec![D("ds")], d: D("d"), o: Some(D("o")) } }
fn dares() { let x = 1; let p = &raw const x; unsafe { print!("{} ", *p); } }
fn one() { let s = s(); print!("{} ", s.ds.n() + s.ds.n()); }
fn two() { let mut s = s(); print!("{} ", s.d.n()); }
fn three() { let s = s(); print!("{} ", s.o.n()); }
fn four(s: &mut S) { print!("{} ", s.ds.n() + s.d.n() + s.o.n()); }
fn five() { let mut s = s(); let c = || s.ds.n() + s.d.n(); let mut c = c; print!("{} ", c()); }
struct Held<F> { f: F, d: D }
impl<F: Fn(u8) -> u8> Held<F> {
    fn call(self) -> u8 { let Held { f, d } = self; let r = f(1); print!("called "); r }
    fn raw(self) -> u8 { let p = &raw const self; let Held { f, d } = self; let r = f(1); print!("called "); r }
    fn part(self) -> F { self.f }
    fn part_if(self, c: bool) -> u8 { if c { let f = self.f; f(2) } else { 0 } }
    fn other(self) -> D { if self.d.0 == "x" { return self.d } D("new") }
}
struct P { a: String, b: u8 }
impl P { fn q(self) -> usize { let p = &raw const self; let P { a, b } = self; a.len() } }
struct F2<F> { f: F, n: u8 }
impl<F: Fn(u8) -> u8> F2<F> { fn q(self) -> u8 { let p = &raw const self; let F2 { f, n } = self; f(n) } }
fn main() { print!("{} {} ", P { a: String::from("abc"), b: 1 }.q(), F2 { f: |x| x + 1, n: 2 }.q());
    dares(); println!(); one(); println!(); two(); println!(); three(); println!(); four(&mut s()); println!(); five(); println!();
    let h = |n| { let d = D("in f"); Held { f: move |x| { let _d = &d; x + n }, d: D("h") } };
    print!("{} ", h(1).call()); println!(); print!("{} ", h(1).raw()); println!();
    let h2 = Held { f: |x: u8| x, d: D("h2") }; print!("{} ", h2.raw()); println!(); print!("{} ", h(1).part()(3)); println!(); print!("{} ", h(1).part_if(true)); print!("{} ", h(1).part_if(false)); println!(); print!("{} ", h(1).other().0); println!();
}
