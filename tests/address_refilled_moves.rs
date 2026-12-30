use std::cell::RefCell;
use std::collections::*;
#[derive(Debug)]
struct S {
    a: i32,
    b: Vec<i32>,
    m: BTreeMap<i32, i32>,
}
struct D(i32);
impl Drop for D {
    fn drop(&mut self) {
        print!("d{} ", self.0);
    }
}
fn eat<T>(_: T) {}
fn id<T>(x: T) -> T {
    x
}
fn new(n: i32) -> S {
    S {
        a: n,
        b: vec![n],
        m: [(n, n)].into(),
    }
}
fn main() {
    unsafe {
        let mut x = vec![1, 2];
        let e = &raw mut x[1];
        let p = &raw const x;
        let y = x;
        x = vec![7, 8];
        *e = 5;
        println!("{:?} {:?} {:?}", y, x, *p);
        let mut x = (1, 2);
        let e = &raw mut x.1;
        let y = x;
        x = (7, 8);
        *e += 5;
        println!("{:?} {:?}", y, x);
        let mut x = (1, String::from("a"));
        let e = &raw mut x.1;
        let y = x;
        x = (7, "b".into());
        (*e).push('!');
        println!("{:?} {:?}", y, x);
        let mut x = [new(1), new(2)];
        let e = &raw mut x[1].a;
        let q = &raw const x[0];
        let y = x;
        x = [new(3), new(4)];
        *e += 5;
        println!("{:?} {:?} {:?}", y, x, *q);
        let mut x = BTreeMap::from([(1, 2)]);
        let e = x.get_mut(&1).unwrap() as *mut i32;
        let y = x;
        x = BTreeMap::from([(1, 3)]);
        *e = 9;
        println!("{:?} {:?}", y, x);
        let mut x = HashMap::from([(1, 2)]);
        let e = x.get_mut(&1).unwrap() as *mut i32;
        let y = x;
        x = HashMap::from([(1, 3)]);
        *e = 9;
        println!("{:?} {:?}", y, x);
        let mut x = new(1);
        let p = &raw mut x;
        for i in 2..5 {
            x = id(x);
            x.a += 1;
            (*p).b.push(i);
            let q = &raw mut x;
            println!("{:?} {}", x, p == q);
        }
        let mut x = new(1);
        let p = &raw mut x;
        let y = Box::new(x);
        x = new(2);
        (*p).a = 6;
        println!("{:?} {:?}", y, x);
        let mut x = new(1);
        let p = &raw mut x;
        let y = [x];
        x = new(2);
        (*p).a = 6;
        println!("{:?} {:?}", y, x);
        let mut x = new(1);
        let p = &raw mut x;
        let S { a, b, m } = x;
        x = new(2);
        (*p).a = 6;
        println!("{a} {b:?} {m:?} {:?}", x);
        let mut x = new(1);
        let p = &raw mut x;
        eat(x.b);
        x = new(2);
        (*p).a = 6;
        println!("{:?}", x);
        let mut x = new(1);
        let p = &raw mut x;
        let f = move || x.a;
        x = new(2);
        (*p).a = 6;
        println!("{:?} {:?}", f(), x);
        let mut x = new(1);
        let p = &raw mut x;
        let f = move || x;
        x = new(2);
        (*p).a = 6;
        println!("{:?} {:?}", f(), x);
        let mut x = new(1);
        let p = &raw mut x;
        let y = if x.a > 0 { x } else { new(8) };
        x = new(2);
        (*p).a = 6;
        println!("{:?} {:?}", y, x);
        let x;
        let p;
        x = new(4);
        p = &raw const x;
        println!("{:?}", *p);
        let mut x = vec![D(1)];
        let p = &raw const x;
        if (*p).len() == 1 {
            eat(x);
        }
        x = vec![D(2), D(3)];
        println!("| {}", (*p).len());
        let y = x;
        x = vec![D(4)];
        println!("| {} {}", (*p).len(), y.len());
        let mut x = HashMap::from([(1, D(5))]);
        let p = &raw const x;
        x = HashMap::from([(1, D(6)), (2, D(6))]);
        println!("| {}", (*p).len());
        eat(x);
        x = HashMap::new();
        println!("| {}", (*p).len());
        let mut x = RefCell::new(D(7));
        let p = &raw const x;
        eat(x);
        x = RefCell::new(D(8));
        println!("| {}", (*p).borrow().0);
    }
}
