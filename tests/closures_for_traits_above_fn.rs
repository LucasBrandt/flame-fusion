trait Handler: Fn(i32, &str) -> String { fn twice(&self, n: i32) -> String { self(n, "a") + &self(n + 1, "b") } }
impl<F: Fn(i32, &str) -> String> Handler for F {}
fn run(h: impl Handler) -> String { h.twice(3) }
fn boxed(h: Box<dyn Handler>) -> String { h(1, "x") }
trait Above<T>: Below<T> {}
trait Below<T>: FnOnce(Option<T>) -> bool { fn go(self, x: T) -> bool where Self: Sized { self(Some(x)) } }
impl<T, F: FnOnce(Option<T>) -> bool> Below<T> for F {}
impl<T, F: FnOnce(Option<T>) -> bool> Above<T> for F {}
fn above<T>(x: T, f: impl Above<T>) -> bool { f.go(x) }
trait Fn0: Fn(i32) -> Self::Out { type Out; }
impl<F: Fn(i32) -> i64> Fn0 for F { type Out = i64; }
fn typed(f: impl Fn0<Out = i64>) -> i64 { f(4) }
fn main() {
    println!("{}", run(|n, s| format!("{}{}", n.pow(2), s.to_uppercase())));
    println!("{}", boxed(Box::new(|n, s| format!("{}{}", n.count_ones(), s.len()))));
    println!("{}", above(String::from("x"), |s| s.unwrap().is_empty()));
    println!("{}", typed(|x| x.into()));
}
