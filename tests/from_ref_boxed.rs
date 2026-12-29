// A reference to a box where one to what is in it is wanted, by functions that are about memory.
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::slice::{from_mut, from_ref};
use std::sync::Arc;

#[derive(Debug)]
struct Node {
    name: String,
    kind: Kind,
}

#[derive(Debug)]
enum Kind {
    Leaf,
    Boxed(Box<Node>),
    Shared(Rc<Node>),
    Many(Vec<Node>),
}

impl Kind {
    fn subs(&self) -> &[Node] {
        match *self {
            Kind::Leaf => &[],
            Kind::Boxed(ref n) => from_ref(n),
            Kind::Shared(ref n) => from_ref(n),
            Kind::Many(ref v) => v,
        }
    }
}

struct Wrapped(Node);

impl Deref for Wrapped {
    type Target = Node;
    fn deref(&self) -> &Node {
        &self.0
    }
}

impl DerefMut for Wrapped {
    fn deref_mut(&mut self) -> &mut Node {
        self.0.name.push('?');
        &mut self.0
    }
}

fn leaf(name: &str) -> Node {
    Node { name: name.to_string(), kind: Kind::Leaf }
}

fn names(list: &[Node]) -> Vec<&str> {
    list.iter().map(|n| n.name.as_str()).collect()
}

fn number(x: &Box<i32>) -> &[i32] {
    from_ref(x)
}

fn wrapped(x: &Wrapped) -> &[Node] {
    from_ref(x)
}

fn wrapped_mut(x: &mut Box<Wrapped>) -> &mut [Node] {
    from_mut(x)
}

fn deep(x: &Rc<Box<Arc<Node>>>) -> &[Node] {
    from_ref(x)
}

fn main() {
    println!("{}", std::mem::size_of::<Box<Node>>());
    let boxed = Kind::Boxed(Box::new(leaf("a")));
    println!("{:?} {}", names(boxed.subs()), boxed.subs()[0].kind.subs().len());
    let shared = Kind::Shared(Rc::new(Node { name: "b".into(), kind: boxed }));
    println!("{:?} {:?}", names(shared.subs()), names(shared.subs()[0].kind.subs()));
    let many = Kind::Many(vec![leaf("c"), leaf("d")]);
    println!("{:?} {:?}", names(many.subs()), Kind::Leaf.subs());
    println!("{:?}", number(&Box::new(7)));
    let mut w = Box::new(Wrapped(leaf("e")));
    wrapped_mut(&mut w)[0].name.push('!');
    println!("{:?}", names(wrapped(&w)));
    println!("{:?}", names(deep(&Rc::new(Box::new(Arc::new(leaf("f")))))));
}
