// A method with `self: Box<Self>` belongs to the Box around its type: for a Box of a Box, it is the outer one.
#[derive(Debug, Clone, Copy)] enum D { L, N(i8) }
trait W { fn w(&self) -> String; fn bx(self: Box<Self>) -> String; }
impl W for D { fn w(&self) -> String { format!("d{self:?}") } fn bx(self: Box<Self>) -> String { format!("bd{self:?}") } }
impl W for Box<D> { fn w(&self) -> String { format!("box-d{:?}", **self) } fn bx(self: Box<Self>) -> String { format!("bbd{:?}", **self) } }
fn gx<T: W>(x: T) -> String { Box::new(x).bx() }
fn gy<T: W>(x: T) -> String { let b: Box<T> = Box::new(x); b.bx() }
fn gz<T: W>(x: Box<T>) -> String { T::bx(x) }
fn gw<T: W>(x: Box<T>) -> String { x.bx() }
fn main() {
    println!("{}", gx(D::L));
    println!("{}", gx(Box::new(D::L)));
    println!("{}", gy(Box::new(D::L)));
    println!("{}", gz(Box::new(Box::new(D::N(1)))));
    println!("{}", gw(Box::new(Box::new(D::L))));
    println!("{}", Box::new(Box::new(D::L)).bx());
    println!("{}", Box::new(D::L).bx());
    let x: Box<dyn W> = Box::new(Box::new(D::L));
    println!("{}", x.bx());
}
