// self: Box<Self> where Self is a reference: whose place somebody asks for.

trait W { fn w(&self) -> String; fn bx(self: Box<Self>) -> String; }
impl W for i64 { fn w(&self) -> String { "w1".to_string() } fn bx(self: Box<Self>) -> String { format!("bx1 {}", self.w()) } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("w4({}) {}", (&**self).w(), self as *const Self as usize % 8) } fn bx(self: Box<Self>) -> String { format!("bx4 {}", self.w()) } }
impl<T: W> W for &T { fn w(&self) -> String { format!("w9({})", (&**self).w()) } fn bx(self: Box<Self>) -> String { format!("bx9 {}", self.w()) } }
fn bd<'a, T: W + 'a>(x: T) -> String { let b: Box<dyn W + 'a> = Box::new(x); b.bx() }
fn bg<T: W>(x: T) -> String { Box::new(x).bx() }
fn main() {
    let mut a = 5i64;
    let mut b = &mut a;
    println!("{}", bg(&b));
    println!("{}", bd(&b));
    println!("{}", bg(&&b));
    println!("{}", bd(&mut b));
    println!("{}", bd(&mut &b)); println!("{} {}", bg(&mut b), bg(&mut &b)); println!("{} {}", bg(7), bd(7)); println!("{} {}", bg(&7), bd(&8)); println!("{}", at(&mut b)); println!("{}", at(&&b));
}
fn at<T: W>(x: T) -> String { let r = Box::new(x); let q = &r; format!("{} {} {}", q.w(), W::w(&**q), (*r).w()) }
