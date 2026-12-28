use std::fmt;
trait Shape { fn sides(&self) -> i32; }
struct Sq; struct Tri(i32);
impl Shape for Sq { fn sides(&self) -> i32 { 4 } }
impl Shape for Tri { fn sides(&self) -> i32 { self.0 } }
impl dyn Shape { fn twice(&self) -> i32 { self.sides() * 2 } fn make(n: i32) -> Box<dyn Shape> { Box::new(Tri(n)) } }
impl fmt::Display for dyn Shape { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{} sides", self.sides()) } }
impl fmt::Debug for dyn Shape { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Shape#{}", self.sides()) } }
impl PartialEq for dyn Shape { fn eq(&self, o: &dyn Shape) -> bool { self.sides() == o.sides() } }
fn show(s: &(dyn Shape + 'static)) -> String { format!("{} {:?} {}", s, s, s.to_string()) }
fn gen<T: fmt::Display + ?Sized>(t: &T) -> String { format!("[{}]", t) }
fn main() {
    let list: Vec<Box<dyn Shape>> = vec![Box::new(Sq), <dyn Shape>::make(3)];
    for s in &list { println!("{} {} {}", s.twice(), show(s.as_ref()), gen(s.as_ref())); }
    println!("{:?}", list);
    println!("{}", *list[0] == *list[1]);
    const N: usize = 2;
    let N2 = 5; let n2 = 6;
    println!("{} {} {}", N, N2, n2);
}
