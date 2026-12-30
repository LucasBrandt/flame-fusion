// What `self` is in the body that a trait gives a method with `self: Box<Self>` or `self: Rc<Self>`, where Self need not be Sized.
use std::rc::Rc;
trait W { fn w(&self) -> String; fn bx(self: Box<Self>) -> String { format!("dbx {}", self.w()) } fn rx(self: Rc<Self>) -> String { format!("drx {}", self.w()) }
  fn by(self: Box<Self>) -> String where Self: Sized { format!("dby {}", self.w()) } fn ry(self: Rc<Self>) -> String where Self: Sized { format!("dry {}", self.w()) } }
impl W for i32 { fn w(&self) -> String { "i".into() } }
impl W for str { fn w(&self) -> String { "str".into() } }
impl W for &str { fn w(&self) -> String { "&str".into() } }
impl<T: W> W for [T; 2] { fn w(&self) -> String { format!("arr {}", self[0].w()) } }
impl<T: W> W for Vec<T> { fn w(&self) -> String { format!("vec {}", self[0].w()) } }
impl<T: W> W for Box<T> { fn w(&self) -> String { format!("box {}", (**self).w()) } }
impl<T: W> W for Rc<T> { fn w(&self) -> String { format!("rc {}", (**self).w()) } }
impl<T: W> W for &[T] { fn w(&self) -> String { format!("&[] {}", self[0].w()) } }
fn main() {
    println!("{}", Box::new(1).bx());
    println!("{}", Box::new("a").bx());
    println!("{}", Box::<str>::from("a").bx());
    println!("{}", Box::new([1, 2]).bx());
    println!("{}", Box::new(vec![1, 2]).bx());
    println!("{}", Box::new(Box::new(1)).bx());
    println!("{}", Box::new(&[1, 2][..]).bx());
    println!("{}", Rc::new(1).rx());
    println!("{}", Rc::new("a").rx());
    println!("{}", Rc::<str>::from("a").rx());
    println!("{}", Rc::new([1, 2]).rx());
    println!("{}", Rc::new(Rc::new(1)).rx());
    println!("{}", Rc::new(Box::new(1)).rx());
    println!("{}", Box::new(1).by());
    println!("{}", Box::new("a").by());
    println!("{}", Box::new(Box::new(1)).by());
    println!("{}", Box::new([1, 2]).by());
    println!("{}", Rc::new(1).ry());
    println!("{}", Rc::new("a").ry());
    println!("{}", Rc::new([1, 2]).ry());
}
