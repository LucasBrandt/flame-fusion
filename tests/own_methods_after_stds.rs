#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct P<T>(T);
impl<T> P<T> {
    fn clone(&mut self) -> String {
        "OWN".into()
    }
    fn eq(&mut self, _: &P<T>) -> String {
        "OWN eq".into()
    }
    fn cmp(&mut self, _: &P<T>) -> String {
        "OWN cmp".into()
    }
    fn to_string(&mut self) -> String {
        "OWN str".into()
    }
    fn hash(&mut self, _: &mut i32) {}
}
impl<T: std::fmt::Display> std::fmt::Display for P<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "P{}", self.0)
    }
}
trait C {
    fn clone(&mut self) -> String {
        "C".into()
    }
    fn eq(&mut self, _: &Self) -> String {
        "C eq".into()
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Q(i32);
impl C for Q {}
fn a() {
    let mut p = P(1);
    println!("{:?}", p.clone());
    println!("{:?}", p.eq(&P(1)));
    println!("{:?}", p.cmp(&P(1)));
    println!("{:?}", p.to_string());
}
fn b() {
    let mut p = Q(1);
    println!("{:?}", p.clone());
    println!("{:?}", p.eq(&Q(1)));
}
fn c() {
    fn g<T: Clone + std::fmt::Debug + Ord + std::fmt::Display>(mut p: P<T>, q: P<T>) {
        println!("{:?}", p.clone());
        println!("{:?}", p.eq(&q));
        println!("{:?}", p.cmp(&q));
        println!("{:?}", p.to_string());
    }
    g(P(1), P(1));
    g(P(&2), P(&3));
    g(P(Box::new(1)), P(Box::new(2)));
}
fn d() {
    let mut p = P(1);
    let r = &mut p;
    println!("{:?}", r.clone());
    println!("{:?}", r.eq(&P(1)));
    println!("{:?}", (*r).clone());
    let mut b = Box::new(P(1));
    println!("{:?}", b.clone());
    println!("{:?}", P(P(1)).clone());
}
fn main() {
    a();
    b();
    c();
    d();
}
