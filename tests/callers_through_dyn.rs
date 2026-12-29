use std::panic::Location;
trait T { fn a(&self) -> u32; #[track_caller] fn b(&self) -> u32; fn d(&self) -> u32 { Location::caller().line() } #[track_caller] fn e(&self) -> u32 { Location::caller().line() } }
struct S; impl T for S {
    #[track_caller]
    fn a(&self) -> u32 { Location::caller().line() }
    fn b(&self) -> u32 { Location::caller().line() }
}
#[track_caller]
fn f(x: u32) -> u32 { Location::caller().line() + x }
fn call(g: fn(u32) -> u32) -> u32 {
    g(0)
}
fn gen<X: T + ?Sized>(x: &X) -> u32 {
    x.a()
}
fn main() {
    let s = S; let d: &dyn T = &s;
    println!("{}", s.a());
    println!("{}", d.a());
    println!("{}", d.b());
    println!("{}", s.b());
    println!("{} {}", d.d(), s.d());
    println!("{} {}", d.e(), s.e());
    println!("{}", gen(&s));
    println!("{}", gen(d));
    println!("{}", call(f));
    println!("{:?}", [0u32, 0].iter().map(|x| f(*x)).collect::<Vec<_>>());
    println!("{:?}", [0u32, 0].into_iter().map(f).collect::<Vec<_>>());
    let h: fn(&S) -> u32 = S::a; println!("{}", h(&s));
}
