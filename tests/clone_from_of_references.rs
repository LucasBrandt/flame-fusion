use std::cell::Cell;
struct Path(Cell<u32>, &'static str);
impl Clone for Path {
    fn clone(&self) -> Self { println!("clone {}", self.1); Path(self.0.clone(), self.1) }
    fn clone_from(&mut self, o: &Self) { println!("{} from {}", self.1, o.1); self.0.set(o.0.get()); self.1 = o.1; }
}
impl Drop for Path { fn drop(&mut self) { println!("drop {}", self.1); } }
#[derive(Clone)] struct Comma(u8);
struct List<T, P> { inner: Vec<(T, P)>, last: Option<Box<T>> }
impl<T: Clone, P: Clone> Clone for List<T, P> {
    fn clone(&self) -> Self { List { inner: self.inner.clone(), last: self.last.clone() } }
    fn clone_from(&mut self, o: &Self) { self.inner.clone_from(&o.inner); self.last.clone_from(&o.last); }
}
fn main() {
    let (a, b, c) = (Path(Cell::new(1), "a"), Path(Cell::new(2), "b"), Path(Cell::new(3), "c"));
    let mut x = List { inner: vec![(&a, Comma(1))], last: Some(Box::new(&b)) };
    let y = List { inner: vec![(&b, Comma(2)), (&c, Comma(3))], last: Some(Box::new(&c)) };
    x.clone_from(&y);
    b.0.set(7); x.last.as_ref().unwrap().0.set(8);
    println!("{:?} {} {}", x.inner.iter().map(|(p, c)| (p.1, p.0.get(), c.0)).collect::<Vec<_>>(), c.0.get(), std::ptr::eq(x.inner[0].0, &b));
    let mut v = [&a, &b]; v.clone_from_slice(&[&c, &a]); v[0].0.set(9);
    let mut o = Some(&a); o.clone_from(&Some(&c)); println!("{} {} {}", v[1].1, o.unwrap().0.get(), c.0.get());
    let mut p = vec![Path(Cell::new(4), "p"), Path(Cell::new(5), "q"), Path(Cell::new(5), "r")];
    p.clone_from(&vec![Path(Cell::new(6), "s"), Path(Cell::new(7), "t")]);
    let mut l = List { inner: vec![(Path(Cell::new(1), "u"), Comma(1))], last: None };
    l.clone_from(&List { inner: vec![(Path(Cell::new(1), "v"), Comma(1))], last: Some(Box::new(Path(Cell::new(1), "w"))) });
    println!("end");
}
