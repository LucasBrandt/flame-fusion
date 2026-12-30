// What is in a type is found by the type, not by its name alone: a P<i32> says nothing about a P<f64>.
use std::cell::{Cell, OnceCell};
use std::sync::OnceLock;
#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct P<T> { x: T }
#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct Two { a: P<i32>, b: P<f64> }
#[derive(Debug, PartialEq, Clone)]
enum Tree<T> { Leaf(T), Node(Vec<Tree<T>>), Other(Box<Tree<f32>>) }
#[derive(Debug, Clone, Default)]
struct Slot<T> { v: T, seen: T }
#[derive(Debug, Default)]
struct Deep { plain: Slot<i32>, moving: Slot<Cell<i32>> }
impl Deep { fn next(&self) -> i32 { self.moving.v.set(self.moving.v.get() + 1); self.moving.v.get() } }
#[derive(Debug)]
struct Lazy { once: OnceCell<i32>, sync: OnceLock<String> }
impl Lazy { fn get(&self) -> i32 { let _ = self.sync.get_or_init(|| "made".into()); *self.once.get_or_init(|| 5) } }
fn main() {
    let nan = Two { a: P { x: 1 }, b: P { x: f64::NAN } };
    let l = vec![nan.clone(), nan];
    println!("{} {} {:?}", l == l, l[0] == l[0], l.partial_cmp(&l));
    let t = vec![Tree::Leaf(1), Tree::Node(vec![Tree::Other(Box::new(Tree::Leaf(f32::NAN)))])];
    println!("{} {}", t == t, t[..1] == t[..1]);
    let d = Deep::default();
    println!("{:?} {} {:?}", d, d.next(), d);
    println!("{:?} {}", (&d, d.next()), d.plain.v + d.plain.seen + d.moving.seen.get());
    let z = Lazy { once: OnceCell::new(), sync: OnceLock::new() };
    println!("{:?} {} {:?}", z, z.get(), z);
}
