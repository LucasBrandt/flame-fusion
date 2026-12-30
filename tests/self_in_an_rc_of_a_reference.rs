// self: Rc<Self> where Self is a reference.
use std::rc::Rc;
trait W { fn w(&self) -> String; fn bx(self: Rc<Self>) -> String; }
impl W for i64 { fn w(&self) -> String { "w1".to_string() } fn bx(self: Rc<Self>) -> String { format!("bx1 {}", self.w()) } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("w4({}) {}", (&**self).w(), self as *const Self as usize % 8) } fn bx(self: Rc<Self>) -> String { format!("bx4 {}", self.w()) } }
impl<T: W> W for &T { fn w(&self) -> String { format!("w9({})", (&**self).w()) } fn bx(self: Rc<Self>) -> String { format!("bx9 {}", self.w()) } }
fn bd<'a, T: W + 'a>(x: T) -> String { let b: Rc<dyn W + 'a> = Rc::new(x); b.bx() }
fn bg<T: W>(x: T) -> String { Rc::new(x).bx() }
fn main() {
    let mut a = 5i64;
    let mut b = &mut a;
    println!("{}", bg(&b));
    println!("{}", bd(&b));
    println!("{}", bg(&&b));
    println!("{}", bd(&mut b));
    println!("{}", bd(&mut &b)); println!("{} {}", bg(&mut b), bg(&mut &b)); println!("{} {}", bg(7), bd(7)); println!("{} {}", bg(&7), bd(&8)); println!("{}", at(&mut b)); println!("{}", at(&&b));
}
fn at<T: W>(x: T) -> String { let r = Rc::new(x); let q = &r; format!("{} {} {}", q.w(), W::w(&**q), (*r).w()) }
