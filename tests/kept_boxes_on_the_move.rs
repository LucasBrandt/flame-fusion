// Boxes of numbers and enums whose addresses are asked for, moved through maps, lists and Options, and called with self: Box<Self>.
use std::collections::HashMap; use std::rc::Rc; use std::cell::RefCell;
trait V { fn v(self: Box<Self>, n: i32) -> i32; fn c(&self) -> Box<dyn V>; fn a(self: Rc<Self>) -> Rc<dyn V>; }
#[derive(Clone, Copy, Debug, PartialEq)] enum Op { Add(i32), Mul(i32) }
impl V for Op { fn v(self: Box<Self>, n: i32) -> i32 { match *self { Op::Add(x) => x + n, Op::Mul(x) => x * n } } fn c(&self) -> Box<dyn V> { Box::new(*self) } fn a(self: Rc<Self>) -> Rc<dyn V> { if *self == Op::Add(1) { Rc::new(Op::Mul(9)) } else { self } } }
impl V for i32 { fn v(self: Box<Self>, n: i32) -> i32 { *self - n } fn c(&self) -> Box<dyn V> { Box::new(self + 1) } fn a(self: Rc<Self>) -> Rc<dyn V> { let k = Rc::strong_count(&self); Rc::new(*self + k as i32) } }
impl<F: Fn(i32) -> i32 + Clone + 'static> V for (F,) { fn v(self: Box<Self>, n: i32) -> i32 { (self.0)(n) } fn c(&self) -> Box<dyn V> { Box::new((self.0.clone(),)) } fn a(self: Rc<Self>) -> Rc<dyn V> { self } }
fn addr<T: ?Sized>(b: &Box<T>) -> usize { &**b as *const T as *const u8 as usize }
fn main() {
    let vs: Vec<Box<dyn V>> = vec![Box::new(Op::Add(3)), Box::new(4), Box::new((|x| x * 100,)), Op::Mul(7).c(), 9.c()];
    let cs: Vec<Box<dyn V>> = vs.iter().map(|v| v.c()).collect();
    println!("{:?} {:?}", vs.into_iter().map(|v| v.v(2)).collect::<Vec<_>>(), cs.into_iter().rev().map(|v| v.v(3)).collect::<Vec<_>>());
    let r: Vec<Rc<dyn V>> = vec![Rc::new(Op::Add(1)), Rc::new(5), Rc::new((|x| x,))];
    for x in r { let y = x.clone().a(); println!("{} {}", y.c().v(10), Rc::strong_count(&x)); }
    let a = Box::new(5); let p = addr(&a); let b = a; println!("{}", p == addr(&b));
    let mut m: HashMap<i32, Box<Op>> = HashMap::new(); m.insert(1, Box::new(Op::Add(1)));
    let q = addr(&m[&1]); let o = m.remove(&1).unwrap(); println!("{} {:?}", q == addr(&o), o.v(1));
    let l = Rc::new(RefCell::new(vec![Box::new(1), Box::new(2)])); let q = addr(&l.borrow()[1]);
    l.borrow_mut().swap(0, 1); println!("{} {:?}", q == addr(&l.borrow()[0]), l);
    let mut o = Some(Box::new(3)); let q = addr(o.as_ref().unwrap()); let t = o.take(); **o.insert(t.unwrap()) += 1; println!("{} {:?}", q == addr(o.as_ref().unwrap()), o);
}
