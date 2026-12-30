// A `&mut` to a Box, or to a reference to one, as a trait object: whose impl it is, and where the changes go.
#[derive(Debug, Clone, Copy)] enum D { L, N(i8) }
trait W { fn w(&self) -> String; fn m(&mut self) -> String; }
impl W for D { fn w(&self) -> String { format!("d{self:?}") } fn m(&mut self) -> String { let o = *self; *self = D::N(3); format!("md{o:?}{self:?}") } }
impl<T: W + ?Sized> W for Box<T> { fn w(&self) -> String { format!("box {}", (**self).w()) } fn m(&mut self) -> String { format!("mbox {}", (**self).m()) } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("mut {}", (**self).w()) } fn m(&mut self) -> String { format!("mm {}", (**self).m()) } }
impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("ref {}", (**self).w()) } fn m(&mut self) -> String { format!("mr {}", (**self).w()) } }
fn dm(x: &mut dyn W) -> String { x.m() + "|" + &x.w() }
fn dr(x: &dyn W) -> String { x.w() }
fn dt<T: W>(mut x: T) -> String { dm(&mut x) + "/" + &dr(&x) }
fn main() {
    let mut d = Box::new(D::L);
    println!("{}", dm(&mut d));
    println!("{}", dm(&mut *d));
    println!("{}", dm(&mut &d));
    println!("{}", dm(&mut &mut d));
    println!("{}", dm(&mut &mut *d));
    println!("{}", dm(&mut &*d));
    println!("{}", dm(&mut &mut &mut d));
    println!("{}", dt(d.clone()));
    println!("{}", dt(&d));
    println!("{}", dt(&mut d));
    println!("{}", dt(&mut *d));
    println!("{}", dt(&&d));
    println!("{}", dt(Box::new(&mut d)));
    println!("{}", dt(Box::new(&d)));
    let mut v = vec![Box::new(D::N(1))];
    for x in &mut v { println!("{}", dm(x)); }
    for mut x in &mut v { println!("{}", dm(&mut x)); }
    let mut b: Box<dyn W> = Box::new(D::N(7));
    println!("{}", dm(&mut b));
    println!("{}", dm(&mut *b));
    println!("{}", dt(&mut b));
    println!("{}", dt(&mut *b));
    println!("{:?} {:?}", d, v);
}
