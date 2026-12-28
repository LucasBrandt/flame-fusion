// Everything people say you cannot write in Rust, now in a language where you always could.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    val: i32,
    next: Option<Box<Node>>,
}

#[derive(Debug, Default)]
struct List {
    head: Option<Box<Node>>,
    len: usize,
}

impl List {
    fn push(&mut self, val: i32) {
        let old = self.head.take();
        self.head = Some(Box::new(Node { val, next: old }));
        self.len += 1;
    }

    fn push_back(&mut self, val: i32) {
        let mut cur = &mut self.head;
        while let Some(node) = cur {
            cur = &mut node.next;
        }
        *cur = Some(Box::new(Node { val, next: None }));
        self.len += 1;
    }

    fn pop(&mut self) -> Option<i32> {
        self.head.take().map(|n| {
            self.head = n.next;
            self.len -= 1;
            n.val
        })
    }

    fn reverse(&mut self) {
        let mut prev = None;
        let mut cur = self.head.take();
        while let Some(mut n) = cur {
            cur = n.next.take();
            n.next = prev;
            prev = Some(n);
        }
        self.head = prev;
    }

    fn bump_all(&mut self) {
        let mut cur = self.head.as_mut();
        while let Some(n) = cur {
            n.val *= 10;
            cur = n.next.as_mut();
        }
    }

    fn to_vec(&self) -> Vec<i32> {
        let mut out = vec![];
        let mut cur = &self.head;
        while let Some(n) = cur {
            out.push(n.val);
            cur = &n.next;
        }
        out
    }
}

#[derive(Debug)]
enum Tree {
    Leaf,
    Node(Box<Tree>, i64, Box<Tree>),
}

impl Tree {
    fn insert(self, v: i64) -> Tree {
        match self {
            Tree::Leaf => Tree::Node(Box::new(Tree::Leaf), v, Box::new(Tree::Leaf)),
            Tree::Node(l, x, r) => {
                if v < x {
                    Tree::Node(Box::new(l.insert(v)), x, r)
                } else {
                    Tree::Node(l, x, Box::new(r.insert(v)))
                }
            }
        }
    }

    fn walk(&self, out: &mut Vec<i64>) {
        if let Tree::Node(l, x, r) = self {
            l.walk(out);
            out.push(*x);
            r.walk(out);
        }
    }

    fn double(&mut self) {
        match self {
            Tree::Leaf => {}
            Tree::Node(l, x, r) => {
                *x *= 2;
                l.double();
                r.double();
            }
        }
    }

    fn depth(&self) -> usize {
        match self {
            Tree::Leaf => 0,
            Tree::Node(l, _, r) => 1 + l.depth().max(r.depth()),
        }
    }
}

#[derive(Debug)]
struct Gnode {
    name: String,
    edges: RefCell<Vec<Rc<Gnode>>>,
    visits: Cell<u32>,
}

fn visit(n: &Rc<Gnode>) -> u32 {
    n.visits.set(n.visits.get() + 1);
    let mut total = 1;
    for e in n.edges.borrow().iter() {
        if e.visits.get() == 0 {
            total += visit(e);
        }
    }
    total
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn advance(&mut self) {
        *self = match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        };
    }

    fn twice(&mut self) {
        self.advance();
        self.advance();
    }
}

struct Crossing {
    lights: Vec<Light>,
    main: Light,
}

fn main() {
    let mut l = List::default();
    for i in 1..=4 {
        l.push(i);
    }
    l.push_back(99);
    println!("{:?} len={}", l.to_vec(), l.len);
    l.reverse();
    l.bump_all();
    println!("{:?} {:?}", l.to_vec(), l.pop());
    println!("{:?}", l.head.as_ref().map(|n| n.val));

    let mut t = Tree::Leaf;
    for v in [5, 2, 8, 1, 9, 3] {
        t = t.insert(v);
    }
    t.double();
    let mut out = Vec::new();
    t.walk(&mut out);
    println!("{:?} depth {}", out, t.depth());

    let a = Rc::new(Gnode {
        name: "a".to_string(),
        edges: RefCell::new(vec![]),
        visits: Cell::new(0),
    });
    let b = Rc::new(Gnode {
        name: "b".to_string(),
        edges: RefCell::new(vec![a.clone()]),
        visits: Cell::new(0),
    });
    a.edges.borrow_mut().push(Rc::clone(&b));
    println!("{} {} {} {}", visit(&a), a.name, b.name, a.visits.get());

    let shared = Rc::new(RefCell::new(5));
    let other = Rc::clone(&shared);
    *other.borrow_mut() += 10;
    *shared.borrow_mut() *= 2;
    println!("{} {:?}", shared.borrow(), Rc::ptr_eq(&shared, &other));

    let mut c = Crossing {
        lights: vec![Light::Red, Light::Green],
        main: Light::Yellow,
    };
    c.main.advance();
    c.lights[1].twice();
    for l in c.lights.iter_mut() {
        l.advance();
    }
    println!("{:?} {:?}", c.main, c.lights);
}
