use std::cell::Cell;
trait Shape { fn name(&self) -> String; fn dup(&self) -> Box<dyn Shape>; }
thread_local!(static N: Cell<u32> = Cell::new(0));
#[derive(Clone)]
struct Circle(u32);
impl Shape for Circle { fn name(&self) -> String { format!("circle {}", self.0) } fn dup(&self) -> Box<dyn Shape> { Box::new(Circle(self.0 + 1)) } }
impl Clone for Box<dyn Shape> { fn clone(&self) -> Self { println!("cloning {}", self.name()); (**self).dup() } }
struct Plain(u32);
impl Clone for Box<Plain> { fn clone(&self) -> Self { println!("plain"); Box::new(Plain(self.0 * 2)) } }
#[derive(Clone)]
struct Holder { a: Box<dyn Shape>, b: Vec<Box<dyn Shape>>, c: Box<Plain> }
fn twice<T: Clone>(x: &T) -> (T, T) { (x.clone(), x.clone()) }
fn main() {
    let x: Box<dyn Shape> = Box::new(Circle(1));
    println!("{}", x.clone().name());
    println!("{}", Clone::clone(&x).name());
    let h = Holder { a: x.clone(), b: vec![x.clone(); 3], c: Box::new(Plain(4)) };
    let g = h.clone();
    println!("{} {} {}", g.a.name(), g.b[2].name(), g.c.0);
    let (p, q) = twice(&x);
    println!("{} {}", p.name(), q.name());
    let v = vec![Some(x.clone())];
    println!("{}", v.clone()[0].as_ref().unwrap().name());
    let w: Vec<_> = g.b.iter().cloned().collect();
    println!("{}", w[0].name());
    let mut z = w.to_vec();
    z.extend_from_slice(&w);
    z.resize(9, x);
    println!("{}", z.iter().map(|x| x.name()).collect::<Vec<_>>().join(","));
}
