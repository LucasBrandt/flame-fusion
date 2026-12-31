// An `impl Clone for Box<dyn P>` with a `clone_from` of its own, in all that it can be in.
trait P {
    fn n(&self) -> String;
    fn d(&self) -> Box<dyn P>;
}
#[derive(Clone)]
struct A(u32);
struct B {
    s: String,
}
impl P for A {
    fn n(&self) -> String {
        format!("A{}", self.0)
    }
    fn d(&self) -> Box<dyn P> {
        Box::new(A(self.0))
    }
}
impl P for B {
    fn n(&self) -> String {
        format!("B{}", self.s)
    }
    fn d(&self) -> Box<dyn P> {
        Box::new(B { s: self.s.clone() })
    }
}
impl Clone for Box<dyn P> {
    fn clone(&self) -> Self {
        println!("clone {}", self.n());
        self.d()
    }
    fn clone_from(&mut self, o: &Self) {
        println!("from {} {}", self.n(), o.n());
        *self = o.d();
    }
}
fn a(n: u32) -> Box<dyn P> {
    Box::new(A(n))
}
fn b(n: u32) -> Box<dyn P> {
    Box::new(B { s: n.to_string() })
}
fn cf<T: Clone>(x: &mut T, y: &T) {
    x.clone_from(y);
}
#[derive(Clone)]
struct H {
    x: Box<dyn P>,
    v: Vec<Box<dyn P>>,
}
fn show(v: &[Box<dyn P>]) {
    println!("{}", v.iter().map(|x| x.n()).collect::<Vec<_>>().join(" "));
}
fn main() {
    let (mut x, y) = (a(1), b(2));
    x.clone_from(&y);
    println!("{}", x.n());
    Clone::clone_from(&mut x, &a(3));
    println!("{}", x.n());
    cf(&mut x, &y);
    println!("{}", x.n());
    let mut v = vec![a(1), b(2), a(3)];
    v.clone_from(&vec![b(1), a(5)]);
    show(&v);
    cf(&mut v, &vec![a(8), b(9), b(10)]);
    show(&v);
    v[..2].clone_from_slice(&[b(20), a(21)]);
    show(&v);
    v.clone_from_slice(&[a(1), a(2), a(3)]);
    show(&v);
    let mut o = Some(a(1));
    o.clone_from(&Some(b(1)));
    println!("{}", o.as_ref().unwrap().n());
    Clone::clone_from(&mut o, &None);
    println!("{}", o.is_none());
    Clone::clone_from(&mut o, &Some(a(7)));
    println!("{}", o.as_ref().unwrap().n());
    let mut h = H { x: a(1), v: vec![a(2)] };
    let k = H {
        x: b(1),
        v: vec![b(2), b(3)],
    };
    h.clone_from(&k);
    println!("{}", h.x.n());
    show(&h.v);
    let mut r = [a(1), b(2)];
    r.clone_from(&[b(3), a(4)]);
    show(&r);
    let mut bv: Box<[Box<dyn P>]> = vec![a(1), a(2)].into();
    bv.clone_from(&vec![b(3), b(4)].into());
    show(&bv);
    let mut bb = Box::new(a(1));
    bb.clone_from(&Box::new(b(5)));
    println!("{}", bb.n());
    let mut d: std::collections::VecDeque<Box<dyn P>> = [a(1), b(2)].into();
    d.clone_from(&[b(3)].into());
    println!("{}", d[0].n());
    let (p, q) = (vec![1], vec![2]);
    let mut r = &p;
    Clone::clone_from(&mut r, &&q);
    println!("{:?} {:?}", r, p);
    let mut m = std::collections::BTreeMap::from([(1, a(1))]);
    m.clone_from(&std::collections::BTreeMap::from([(1, b(1)), (2, a(2))]));
    println!("{}", m.values().map(|x| x.n()).collect::<Vec<_>>().join(" "));
    let mut t = (a(1), 2);
    t.clone_from(&(b(2), 3));
    println!("{} {}", t.0.n(), t.1);
}
