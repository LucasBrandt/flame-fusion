// A Box<&dyn W>: what is in the Box becomes the object, not the Box.
use std::rc::Rc; use std::fmt::Debug; use std::any::Any;
trait W { fn w(&self) -> String; fn m(&mut self) -> String { "m".into() } }
impl W for f64 { fn w(&self) -> String { format!("f{}", self) } fn m(&mut self) -> String { *self += 1.0; self.w() } }
impl<T: W + ?Sized> W for Box<T> { fn w(&self) -> String { format!("box({})", (**self).w()) } fn m(&mut self) -> String { format!("box({})", (**self).m()) } }
impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("ref({})", (**self).w()) } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("mut({})", (**self).w()) } fn m(&mut self) -> String { format!("mut({})", (**self).m()) } }
impl<T: W + ?Sized> W for Rc<T> { fn w(&self) -> String { format!("rc({})", (**self).w()) } }
fn main() {
    let d = 1.5; let x: Box<&dyn W> = Box::new(&d); println!("{} {}", x.w(), (**x).w());
    let mut e = 2.5; { let mut y: Box<&mut dyn W> = Box::new(&mut e); println!("{} {} {}", y.m(), y.w(), (**y).m()); } println!("{}", e);
    let z: Box<Rc<dyn W>> = Box::new(Rc::new(3.5)); println!("{} {} {}", z.w(), (*z).w(), Rc::strong_count(&z));
    let r = Rc::new(4.5); let q: Box<Rc<dyn W>> = Box::new(r.clone()); println!("{} {}", q.w(), Rc::strong_count(&r));
    let a: Box<&dyn Any> = Box::new(&d); println!("{:?}", a.downcast_ref::<f64>()); let g: Box<&dyn Debug> = Box::new(&d); println!("{:?}", g);
    let v: Vec<Box<&dyn W>> = vec![Box::new(&d), Box::new(&e)]; println!("{}", v.iter().map(|x| x.w()).collect::<String>());
    let b: Box<dyn W> = Box::new(&d); println!("{}", b.w()); let c: Box<dyn W> = Box::new(Box::new(5.5)); println!("{}", c.w());
}
