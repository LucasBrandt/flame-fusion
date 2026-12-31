trait V {
    fn nth(&mut self, n: usize) -> String {
        format!("nth{}", n)
    }
    fn mu(&mut self) -> String;
}
impl V for &'static str {
    fn mu(&mut self) -> String {
        *self = "new";
        format!("mu {}", self)
    }
}
struct W<T> {
    t: T,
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
    println!("{}", W { t: "a" }.t.nth(1));
}
fn a2() {
    println!("{}", W { t: "a" }.t.mu());
}
fn b() {
    let u = "a";
    println!(
        "{}",
        W {
            t: {
                let z = &u;
                z
            }
            .clone()
        }
        .t
        .mu()
    );
}
fn c() {
    println!("{}", (|x: &&'static str| x.clone())(&"b").mu());
}
fn d() {
    println!("{}", V::mu(&mut std::iter::repeat("a").next().unwrap()));
}
fn e() {
    println!("{}", V::mu(&mut *P("a")));
}
fn f() {
    println!("{}", V::mu(&mut { "a" }));
}
fn h() {
    println!(
        "{}",
        {
            let u = "a";
            u
        }
        .mu()
    );
}
fn main() {
    a();
    a2();
    b();
    c();
    d();
    e();
    f();
    h();
}
