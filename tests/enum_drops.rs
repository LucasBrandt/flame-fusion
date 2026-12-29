// Enums with a Drop, also one that turns itself into another variant there; clone() looks through what has none.
use std::ops::Deref; use std::rc::Rc;
#[derive(Clone, Debug)] struct Config { list: Vec<i32> }
struct Lazy { c: Config } 
impl Deref for Lazy { type Target = Config; fn deref(&self) -> &Config { &self.c } }
#[derive(Clone)] struct Both(Rc<Config>);
impl Deref for Both { type Target = Config; fn deref(&self) -> &Config { &self.0 } }
struct Two(Lazy); impl Deref for Two { type Target = Lazy; fn deref(&self) -> &Lazy { &self.0 } }
#[derive(Clone, Debug)] enum Tree { Leaf, Node(Box<Tree>, Vec<Tree>) }
impl Tree { fn simple(&self) -> bool { matches!(self, Tree::Leaf) } }
impl Drop for Tree { fn drop(&mut self) {
    match *self { Tree::Leaf => return, Tree::Node(ref b, ref v) if b.simple() && v.is_empty() => { println!("small"); return } _ => {} }
    let mut stack = vec![std::mem::replace(self, Tree::Leaf)];
    while let Some(mut t) = stack.pop() { println!("pop {}", t.simple()); if let Tree::Node(ref mut b, ref mut v) = t { stack.push(std::mem::replace(&mut **b, Tree::Leaf)); stack.extend(v.drain(..)); } }
} }
struct Holder { t: Tree }
enum E { A(i32), B }
impl Drop for E { fn drop(&mut self) { match self { E::A(x) => println!("A{x}"), E::B => println!("B") } } }
fn main() {
    let _x = E::A(1); let _y = E::B;
    let l = Lazy { c: Config { list: vec![1] } };
    let mut a = l.clone(); a.list.push(2); println!("{:?} {:?}", a.list, l.list);
    let t = Two(l); let mut b = t.clone(); b.list.push(3); println!("{:?} {:?}", b, t.list);
    let r = (&t).clone(); println!("{}", r.list.len());
    let x = Both(Rc::new(b)); let y = x.clone(); println!("{}", Rc::strong_count(&y.0));
    let n = Tree::Node(Box::new(Tree::Leaf), vec![]); drop(n);
    let h = Holder { t: Tree::Node(Box::new(Tree::Node(Box::new(Tree::Leaf), vec![Tree::Leaf])), vec![Tree::Leaf]) };
    let o = Some(Box::new(Tree::Node(Box::new(Tree::Leaf), vec![Tree::Leaf])));
    println!("dropping"); drop(h); println!("opt"); drop(o); println!("vec"); let _v = vec![Tree::Node(Box::new(Tree::Leaf), vec![Tree::Leaf])];
}
