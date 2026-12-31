trait V {
    fn chars(&self) -> &'static str {
        "V"
    }
    fn len(&self) -> &'static str {
        "V.len"
    }
}
impl V for &'static str {}
impl V for Vec<i32> {}
impl V for i32 {}
fn a() {
    fn g() -> Box<impl V + Clone> {
        Box::new("t5")
    }
    let t = g();
    println!("{}", t.chars());
    println!("{}", t.clone().chars());
    let y = Some(t.clone()).unwrap();
    println!("{}", y.chars());
}
fn b() {
    fn g() -> Box<impl V + Clone> {
        Box::new(vec![1])
    }
    let t = g();
    println!("{}", t.len());
    println!("{}", t.clone().len());
    let y = Some(t.clone()).unwrap();
    println!("{}", y.len());
}
fn c() {
    fn g<T: V + Clone>(t: Box<T>) {
        println!("{}", t.clone().len());
        let y = t.clone();
        println!("{}", y.len());
    }
    g(Box::new("a"));
    g(Box::new(vec![1]));
}
fn main() {
    a();
    b();
    c();
}
