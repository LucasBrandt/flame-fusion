// Clones of whatever has Boxes in it that are objects of their own share none of them.
use std::rc::Rc; use std::collections::*;
#[derive(Clone, Copy, Debug)] struct P(i32);
fn main() {
    tuples();
    // Who asks where it is and moves it gets Boxes that are objects of their own.
    { let b = Box::new(1); let p = &*b as *const i32; let v = vec![b]; println!("{}", p == &*v[0] as *const i32); }
  let s = [Box::new(1), Box::new(2)]; let mut v: Vec<Box<i32>> = Vec::from(&s[..]); *v[0] += 5; println!("{:?} {:?}", s, v);
  let mut b: Box<[Box<i32>]> = (&s[..]).into(); *b[0] += 5; println!("{:?} {:?}", s, b); let mut r: Rc<[Box<i32>]> = Rc::from(&s[..]); *Rc::get_mut(&mut r).unwrap()[0] += 5; println!("{:?} {:?}", s, r);
  let mut c = [&s[..], &s[..]].concat(); *c[0] += 5; println!("{:?} {:?}", s, c); let mut j = [&s[..], &s[..]].join(&Box::new(7)); *j[0] += 5; *j[2] += 1; println!("{:?} {:?}", s, j);
  let mut t = s.to_vec(); *t[0] += 5; t.resize(4, Box::new(3)); *t[2] += 1; println!("{:?} {:?}", s, t); t.fill(Box::new(4)); *t[2] += 1; println!("{:?}", t); let mut t = vec![Box::new(5); 3]; *t[1] += 1; println!("{:?}", t);
  let m = HashMap::from([(1, Box::new(1))]); let mut n = m.clone(); **n.get_mut(&1).unwrap() += 1; println!("{:?} {:?}", m, n); let mut g = m.get(&1).cloned().unwrap(); *g += 9; println!("{:?} {}", m, g);
  let d: VecDeque<_> = s.iter().cloned().collect(); let mut e = d.clone(); *e[1] += 1; println!("{:?} {:?}", d, e); let mut q = d.iter().cycle().take(3).cloned().collect::<Vec<_>>(); *q[2] += 4; println!("{:?} {:?}", d, q);
  let mut it = std::iter::repeat((1, Box::new(1))).take(2).collect::<Vec<_>>(); *it[0].1 += 1; println!("{:?}", it); let mut a = std::array::from_fn::<_, 2, _>(|i| Box::new(i)).clone(); *a[0] += 1; println!("{:?}", a);
  let x = Rc::new((1, Box::new(1))); let y = x.clone(); let mut u = Rc::unwrap_or_clone(x); *u.1 += 1; println!("{:?} {:?}", y, u); let mut z = y.clone(); *Rc::make_mut(&mut z).1 += 1; println!("{:?} {:?}", y, z);
  let f = { let b = (1, Box::new(1)); move || { let mut c = b.clone(); *c.1 += 1; (b.1.clone(), c.1) } }; println!("{:?} {:?}", f(), f.clone()());
}
fn tuples() {
  let mut a = (1, Box::new(1)); let b = (2, Box::new(2)); a.clone_from(&b); *a.1 += 1; println!("{:?} {:?}", a, b);
  let c = b.clone(); let mut c2 = b.clone(); *c2.1 += 1; println!("{:?} {:?} {:?}", b, c, c2);
  let mut v = vec![(1, Box::new(1))]; let mut w = v.clone(); *w[0].1 += 1; w.extend_from_slice(&v); *w[1].1 += 5; println!("{:?} {:?}", v, w); w.clone_from(&v); *w[0].1 += 5; v.extend_from_within(..); *v[1].1 += 7; println!("{:?} {:?}", v, w);
  let mut o = Some((1, Box::new(1))); let mut p = o.clone(); p.as_mut().unwrap().1 = Box::new(3); *o.as_mut().unwrap().1 += 9; println!("{:?} {:?}", o, p); p.clone_from(&o); *p.as_mut().unwrap().1 += 1; println!("{:?} {:?}", o, p);
  let x = [(1, Box::new(1)); 1]; let mut y = x.clone(); *y[0].1 += 1; println!("{:?} {:?}", x, y);
  let mut z = Box::new((1, Box::new(1))); let q = z.clone(); *z.1 += 1; println!("{:?} {:?}", z, q); (*z).clone_from(&q); *z.1 += 4; println!("{:?} {:?}", z, q);
  let mut t = ((1, 2), P(1)); let u = t.clone(); t.0.0 += 1; t.1.0 += 1; println!("{:?} {:?}", t, u); t.clone_from(&u); t.0.0 += 5; println!("{:?} {:?}", t, u);
}
