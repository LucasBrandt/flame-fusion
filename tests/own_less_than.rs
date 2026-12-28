use std::cmp::Ordering;
struct V(Vec<i32>);
impl PartialEq for V { fn eq(&self, o: &V) -> bool { self.0 == o.0 } }
impl PartialOrd for V {
    fn partial_cmp(&self, o: &V) -> Option<Ordering> { print!("cmp "); self.0.partial_cmp(&o.0) }
    fn lt(&self, o: &V) -> bool { print!("lt "); self.0.lt(&o.0) }
    fn ge(&self, o: &V) -> bool { print!("ge "); (*self.0).ge(&*o.0) }
}
fn less<T: PartialOrd>(a: &T, b: &T) -> bool { a < b }
fn main() {
    let (a, b) = (V(vec![1]), V(vec![2]));
    println!("{}", a < b); println!("{}", a > b); println!("{}", a >= b); println!("{}", a <= b); println!("{}", a.lt(&b)); println!("{}", a.gt(&b)); println!("{}", less(&a, &b));
    println!("{:?}", a.partial_cmp(&b)); println!("{}", &a < &b); println!("{}", 1.lt(&2)); println!("{}", "a".ge("b"));
}
