trait V {
    fn mu(&mut self) -> String;
    fn go(&self) -> String;
}
impl V for &'static str {
    fn go(&self) -> String {
        format!("go {}", self)
    }
    fn mu(&mut self) -> String {
        *self = "new";
        format!("mu {}", self)
    }
}
impl V for i32 {
    fn go(&self) -> String {
        format!("go {}", self)
    }
    fn mu(&mut self) -> String {
        *self += 1;
        format!("mu {}", self)
    }
}
struct P<T>(T);
impl<T> std::ops::Deref for P<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> std::ops::DerefMut for P<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
fn a() {
    let mut p = P("a");
    println!("{} {}", <&'static str>::mu(&mut p), p.0);
}
fn b() {
    let mut p = P(1);
    println!("{} {}", <i32>::mu(&mut p), p.0);
}
fn c() {
    println!("{}", <i32>::mu(&mut P(1)));
}
fn d() {
    println!("{}", <&'static str>::mu(&mut P("a")));
}
fn e() {
    fn t(x: &mut &'static str) -> String {
        x.mu()
    }
    println!("{}", t(&mut P("a")));
    let mut p = P("b");
    println!("{} {}", t(&mut p), p.0);
}
fn f() {
    let mut p = P(P("a"));
    println!("{} {}", <&'static str>::mu(&mut p), p.0 .0);
    println!("{}", <&'static str>::go(&p));
    let mut b = Box::new(P("a"));
    println!("{} {}", <&'static str>::mu(&mut b), b.0);
}
fn g() {
    let mut p = P("a");
    let r = &mut p;
    println!("{}", <&'static str>::mu(r));
    println!("{}", p.0);
    let mut b = Box::new("a");
    println!("{} {}", <&'static str>::mu(&mut b), b);
}
fn h() {
    let mut p = P(String::from("a"));
    impl V for String {
        fn go(&self) -> String {
            format!("go {}", self)
        }
        fn mu(&mut self) -> String {
            self.push('x');
            self.clone()
        }
    }
    println!("{} {}", String::mu(&mut p), p.0);
    println!("{}", <String as V>::mu(&mut P(String::from("a"))));
    println!("{}", <String as V>::go(&P(String::from("a"))));
}
fn main() {
    a();
    b();
    c();
    d();
    e();
    f();
    g();
    h();
}
