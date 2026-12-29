// What impl Trait returns has the trait's by-value default methods, however deep they wrap.
trait Step: Sized { fn go(self) -> String; fn wrap(self) -> impl Step { W(self) } fn len(self) -> usize { self.go().len() } fn also<X: std::fmt::Display>(self, x: X) -> String { format!("{}{x}", self.go()) } }
struct A; struct W<S>(S); struct N(L); struct L(u8); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
impl Step for A { fn go(self) -> String { "a".into() } }
impl<S: Step> Step for W<S> { fn go(self) -> String { format!("w{}", self.0.go()) } }
impl Step for N { fn go(self) -> String { format!("n{}", self.0.0) } }
fn mk() -> impl Step { A } fn nn(i: u8) -> impl Step { N(L(i)) }
trait Shape { fn area(&self) -> f64; fn into_area(self: Box<Self>) -> f64 { self.area() } fn eat(self) -> f64 where Self: Sized { self.area() + 1.0 } }
struct Q(f64); impl Shape for Q { fn area(&self) -> f64 { self.0 } }
fn main() {
    println!("{}", mk().wrap().wrap().go()); println!("{} {}", mk().wrap().len(), mk().wrap().also(3));
    println!("{}", nn(1).wrap().go()); println!("{}", nn(2).len()); println!("{}", nn(3).wrap().also('x')); { let _unused = nn(4).wrap(); println!("end"); }
    let b: Box<dyn Shape> = Box::new(Q(2.0)); println!("{} {}", b.into_area(), Q(3.0).eat());
}
