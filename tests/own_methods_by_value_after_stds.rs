#[derive(Clone, Debug, PartialEq, PartialOrd)]
struct V(i32);
impl V {
    fn clone(self) -> String {
        "OWN".into()
    }
    fn eq(self, _: &V) -> String {
        "OWN eq".into()
    }
    fn to_string(self) -> String {
        "OWN str".into()
    }
    fn next(self) -> String {
        "OWN next".into()
    }
    fn max(self, _: V) -> String {
        "OWN max".into()
    }
    fn into_iter(self) -> String {
        "OWN ii".into()
    }
    fn partial_cmp(self, _: &V) -> i32 {
        3
    }
}
impl std::fmt::Display for V {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "V{}", self.0)
    }
}
impl Iterator for V {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        self.0 += 1;
        Some(self.0)
    }
}
fn a() {
    let p = V(1);
    println!("{:?}", V(1).clone());
    println!("{:?}", V(1).eq(&p));
    println!("{:?}", V(1).to_string());
    println!("{:?}", V(1).next());
    println!("{:?}", V(1).max(V(2)));
    println!("{:?}", V(1).into_iter());
    println!("{}", V(1).partial_cmp(&V(2)));
}
fn b() {
    let p = &V(1);
    println!("{:?}", p.clone());
    println!("{:?}", p.eq(&p));
    println!("{:?}", p.to_string());
    println!("{:?}", p.partial_cmp(&V(2)));
}
fn c() {
    let p = &mut V(1);
    println!("{:?}", p.next());
    println!("{:?}", p.next());
}
fn d() {
    let b = Box::new(V(1));
    println!("{:?}", b.clone());
    println!("{:?}", b.to_string());
    let r = std::rc::Rc::new(V(4));
    println!("{:?}", r.to_string());
    println!("{:?}", r.clone());
}
fn main() {
    a();
    b();
    c();
    d();
}
