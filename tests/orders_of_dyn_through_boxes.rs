use std::cmp::Ordering;
trait Sh { fn a(&self) -> i32; } struct C(i32); impl Sh for C { fn a(&self) -> i32 { self.0 } } struct R(i32, i32); impl Sh for R { fn a(&self) -> i32 { self.0 * self.1 } }
impl PartialEq for dyn Sh { fn eq(&self, o: &dyn Sh) -> bool { self.a() == o.a() } } impl Eq for dyn Sh {} impl PartialOrd for dyn Sh { fn partial_cmp(&self, o: &dyn Sh) -> Option<Ordering> { self.a().partial_cmp(&o.a()) } } impl Ord for dyn Sh { fn cmp(&self, o: &dyn Sh) -> Ordering { self.a().cmp(&o.a()) } }
fn b(x: i32) -> Box<dyn Sh> { if x > 2 { Box::new(R(x, 1)) } else { Box::new(C(x)) } }
fn g<T: Ord>(x: &mut T, y: &mut T) { println!("{:?} {:?}", x.partial_cmp(&y), x.cmp(&y)); println!("{:?} {:?}", (*x).partial_cmp(&*y), (*x).cmp(y)); println!("{} {}", x.eq(&y), x.ne(&y)); println!("{:?}", Ord::cmp(x, y)); println!("{:?}", Ord::cmp(&x, &y)); std::mem::swap(x, y); }
fn main() {
    let (mut p, mut q) = (b(1), b(3)); g(&mut p, &mut q); println!("{} {}", p.a(), q.a());
    let (r, s) = (&mut p, &mut q); println!("{:?} {:?} {:?}", r.partial_cmp(&s), r.cmp(&s), (*r).cmp(&*s)); println!("{} {}", r.eq(&s), r.ne(&s)); println!("{:?}", Ord::cmp(&r, &s)); println!("{:?}", PartialOrd::partial_cmp(&*r, &*s)); *r = b(9); println!("{}", p.a());
    let mut v = vec![b(3), b(1), b(2)]; v.sort(); println!("{}", v[0].a()); println!("{}", v.iter_mut().max().unwrap().a()); v.sort_by(|x, y| y.cmp(x)); println!("{}", v[0].a()); println!("{}", v.iter_mut().min_by(|x, y| x.cmp(y)).unwrap().a()); println!("{:?}", v.iter_mut().map(|x| x.a()).max());
}
