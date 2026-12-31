// Trait objects with a PartialOrd and an Ord of their own, that do not agree: which one is asked, by operators, sorts and in collections.
use std::{
    cmp::{Ordering, Reverse},
    collections::*,
    rc::Rc,
};
trait Sh {
    fn a(&self) -> i32;
}
struct C(i32);
impl Sh for C {
    fn a(&self) -> i32 {
        self.0
    }
}
struct R(i32, i32);
impl Sh for R {
    fn a(&self) -> i32 {
        self.0 * self.1
    }
}
impl PartialEq for dyn Sh {
    fn eq(&self, o: &dyn Sh) -> bool {
        print!("e ");
        self.a() == o.a()
    }
}
impl Eq for dyn Sh {}
impl PartialOrd for dyn Sh {
    fn partial_cmp(&self, o: &dyn Sh) -> Option<Ordering> {
        print!("p ");
        self.a().partial_cmp(&o.a())
    }
}
impl Ord for dyn Sh {
    fn cmp(&self, o: &dyn Sh) -> Ordering {
        print!("c ");
        o.a().cmp(&self.a())
    }
}
fn b(x: i32) -> Box<dyn Sh> {
    if x > 2 {
        Box::new(R(x, 1))
    } else {
        Box::new(C(x))
    }
}
fn lt<T: PartialOrd + ?Sized>(x: &T, y: &T) -> bool {
    x < y
}
fn srt<T: Ord>(x: &mut [T]) {
    x.sort();
}
fn sru<T: PartialOrd>(x: &mut [T]) {
    for i in 0..x.len() {
        for j in 0..i {
            if x[i] < x[j] {
                x.swap(i, j);
            }
        }
    }
}
fn mx<T: Ord>(x: T, y: T) -> T {
    x.max(y)
}
fn main() {
    let (p, q) = (b(1), b(2));
    println!("{} {}", *p < *q, lt(&p, &q));
    println!("{}", lt(&*p, &*q));
    println!("{}", p > q);
    println!("{}", vec![b(1), b(2)] < vec![b(1), b(3)]);
    println!("{}", Some(b(1)) <= Some(b(1)));
    println!("{}", (b(1), 2) > (b(1), 1));
    let (mut p, mut q) = (b(1), b(4));
    {
        let (r, s) = (&mut p, &mut q);
        println!("{} {} {}", r < s, r.lt(&s), r >= s);
        println!("{} {}", *r < b(0), lt(r, s));
        println!("{:?} {}", r.cmp(&s), lt(&r, &s));
        println!("{}", mx(r, s).a());
    }
    let mut l = vec![b(3), b(1), b(2)];
    srt(&mut l);
    println!("{:?}", l.iter().map(|x| x.a()).collect::<Vec<_>>());
    sru(&mut l);
    println!("{:?}", l.iter().map(|x| x.a()).collect::<Vec<_>>());
    {
        let mut m: Vec<&mut Box<dyn Sh>> = l.iter_mut().collect();
        srt(&mut m);
        println!("{:?}", m.iter().map(|x| x.a()).collect::<Vec<_>>());
        sru(&mut m);
        println!("{:?}", m.iter().map(|x| x.a()).collect::<Vec<_>>());
    }
    println!("{}", l.iter().max().unwrap().a());
    println!("{}", l.iter().min_by(|x, y| x.partial_cmp(y).unwrap()).unwrap().a());
    println!("{}", l.is_sorted());
    println!("{}", mx(b(1), b(2)).a());
    println!("{}", b(5).clamp(b(1), b(4)).a());
    println!("{}", Reverse(b(1)) < Reverse(b(2)));
    println!("{}", Rc::new(b(1)) < Rc::new(b(2)));
    let r: Rc<dyn Sh> = Rc::new(C(1));
    println!("{}", r < Rc::new(C(2)) as Rc<dyn Sh>);
    println!("{}", r.lt(&r));
    let t: BTreeSet<Box<dyn Sh>> = [3, 1, 2].map(b).into();
    println!("{:?}", t.iter().map(|x| x.a()).collect::<Vec<_>>());
    let mut h = BinaryHeap::from([3, 1, 2].map(b));
    println!("{}", h.pop().unwrap().a());
}
