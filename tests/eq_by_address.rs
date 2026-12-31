// Types whose values are only equal to themselves, wherever they are: `std::ptr::eq(self, other)`.
use std::fmt::Debug;
use std::ptr;

#[derive(Debug)]
enum Shape {
    Dot,
    Line(i32),
    Box { w: i32, h: i32 },
}
impl PartialEq for Shape {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
#[derive(Debug)]
struct Node(i32);
impl PartialEq for Node {
    fn eq(&self, o: &Node) -> bool {
        ptr::eq(self, o)
    }
}
#[derive(Debug, Clone, Copy)]
struct Copied(u8);
impl PartialEq for Copied {
    fn eq(&self, o: &Copied) -> bool {
        self as *const Copied == o as *const Copied
    }
}
#[derive(Debug)]
enum Plain {
    A,
    B,
}
impl PartialEq for Plain {
    fn eq(&self, o: &Plain) -> bool {
        ptr::eq(self, o)
    }
}
trait Same {
    fn same(&self, o: &Self) -> bool;
}
impl<T> Same for T {
    fn same(&self, o: &T) -> bool {
        ptr::eq(self, o)
    }
}
fn both<T: PartialEq + Debug>(what: &str, a: &T, b: &T) {
    println!("{}: {} {} {} {}", what, a == a, a == b, a != a, a != b);
}

fn main() {
    let (a, b) = (Shape::Line(1), Shape::Line(1));
    both("line", &a, &b);
    let (c, d) = (Shape::Dot, Shape::Dot);
    both("dot", &c, &d);
    let (e, f) = (Shape::Box { w: 1, h: 2 }, Shape::Box { w: 1, h: 2 });
    both("box", &e, &f);
    let (g, h) = (Node(1), Node(1));
    both("node", &g, &h);
    let (i, j) = (Copied(1), Copied(1));
    both("copied", &i, &j);
    let (p, q) = (Plain::A, Plain::A);
    both("plain", &p, &q);
    let r = Plain::B;
    both("plain b", &r, &q);
    let list = vec![Shape::Dot, Shape::Dot, Shape::Line(3)];
    println!("{} {}", list[0] == list[0], list[0] == list[1]);
    println!("{:?}", list.iter().position(|x| x == &list[2]));
    let boxed = (Box::new(Shape::Dot), Box::new(Shape::Dot));
    println!("{} {}", boxed.0 == boxed.0, boxed.0 == boxed.1);
    println!("{} {} {} {}", a.eq(&a), a.ne(&a), PartialEq::eq(&a, &a), Shape::eq(&a, &b));
    println!("{} {}", a == a, a != a);
    assert_eq!(a, a);
    assert_ne!(a, b);
    println!("{} {}", a.same(&a), a.same(&b));
    println!("{} {}", 5i32.same(&6), p.same(&p));
    let moved = a;
    println!("{}", moved == moved);
}
