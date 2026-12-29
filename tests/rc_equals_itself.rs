// An Rc is equal to itself without a look inside, if what is inside is Eq.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

struct Total(Cell<u32>);

impl PartialEq for Total {
    fn eq(&self, other: &Total) -> bool {
        self.0.set(self.0.get() + 1);
        other.0.set(other.0.get() + 1);
        false
    }
}

impl Eq for Total {}

struct Partial(Cell<u32>);

impl PartialEq for Partial {
    fn eq(&self, other: &Partial) -> bool {
        self.0.set(self.0.get() + 1);
        other.0.set(other.0.get() + 1);
        false
    }
}

#[derive(PartialEq, Eq)]
struct Node {
    name: String,
    next: RefCell<Option<Rc<Node>>>,
}

fn same<T: PartialEq>(a: &T, b: &T) -> (bool, bool) {
    (a == b, a != b)
}

fn main() {
    let a = Rc::new(Total(Cell::new(0)));
    let b = Rc::clone(&a);
    println!("{} {} {:?} {}", a == b, a != b, same(&a, &b), a.0.get());
    let c = Rc::new(Total(Cell::new(0)));
    println!("{} {} {} {}", a == c, a != c, a.0.get(), c.0.get());
    let p = Rc::new(Partial(Cell::new(0)));
    println!("{} {} {}", p == p.clone(), p != p, p.0.get());
    let x = Arc::new(Total(Cell::new(0)));
    println!("{} {}", x == x.clone(), x.0.get());
    let first = Rc::new(Node { name: "first".to_string(), next: RefCell::new(None) });
    let second = Rc::new(Node { name: "second".to_string(), next: RefCell::new(Some(Rc::clone(&first))) });
    *first.next.borrow_mut() = Some(Rc::clone(&second));
    println!("{} {}", first == first, first == second);
    println!("{} {}", first.name, second.name);
    let nan = Rc::new(f64::NAN);
    println!("{}", nan == nan.clone());
}
