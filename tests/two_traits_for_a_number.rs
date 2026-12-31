trait R {
    fn sort(&self) -> String {
        "R.sort".into()
    }
    fn sum(&self) -> String {
        "R.sum".into()
    }
    fn who(self) -> String
    where
        Self: Sized,
    {
        "R.who".into()
    }
}
trait S {
    fn sort(self) -> String
    where
        Self: Sized,
    {
        "S.sort".into()
    }
    fn sum(&mut self) -> String {
        "S.sum".into()
    }
    fn who(&self) -> String {
        "S.who".into()
    }
}
impl R for f64 {}
impl S for f64 {}
impl R for i32 {}
impl S for i32 {}
impl R for u8 {
    fn who(self) -> String {
        "R.who u8".into()
    }
}
fn a() {
    let y = 8.5;
    println!("{} {}", y.sort(), y.sum());
    println!("{} {}", 2.5f64.sort(), (&2.5).sort());
    if let Some(mut y) = Some(vec![2.5f64].into_iter().next().unwrap()) {
        println!("{}", y.sum());
    }
}
fn b() {
    let y = 5;
    println!("{} {} {}", y.sort(), y.sum(), y.who());
    println!("{} {}", 7.who(), (&8).who());
    println!("{}", (&mut 7).who());
    let l = [1, 2];
    println!("{} {}", l[0].who(), l.iter().map(|x| x.who()).collect::<String>());
}
fn c() {
    let z = 6;
    println!("{}", z.who());
    let w: u8 = z;
    println!("{}", w.who());
}
fn main() {
    a();
    b();
    c();
}
