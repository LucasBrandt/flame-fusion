trait Borrowish<T> { fn get(&self) -> T; }
impl<T: Sample> Borrowish<T> for T { fn get(&self) -> T { *self } }
impl<'a, T: Sample> Borrowish<T> for &'a T { fn get(&self) -> T { **self } }
trait Sample: Copy { fn name() -> &'static str; }
impl Sample for u64 { fn name() -> &'static str { "u64" } }
impl Sample for i32 { fn name() -> &'static str { "i32" } }
fn range<T: Sample, A: Borrowish<T>, B: Borrowish<T>>(a: A, b: B) -> (T, T, &'static str) { (a.get(), b.get(), T::name()) }
struct Wrap(u64);
fn need(x: u64) -> Wrap { Wrap(x) }
trait Conv<X> { fn conv(self) -> X; }
impl Conv<String> for u8 { fn conv(self) -> String { format!("<{}>", self) } }
fn take<X, C: Conv<X>>(c: C) -> X { c.conv() }
fn main() {
    let (a, b, n) = range(3, 4);
    let w = need(a);
    println!("{} {} {}", w.0, b, n);
    let (c, _, m) = range(5, &6);
    println!("{} {}", c + 1i32, m);
    println!("{}", take(7).len());
}
