use std::rc::Rc;
trait W { fn w(&self) -> String; }
impl W for fn(u8) { fn w(&self) -> String { "w9".to_string() } }
struct D; impl Drop for D { fn drop(&mut self) { println!("drop"); } } impl W for D { fn w(&self) -> String { "D".to_string() } }
impl<T: W> W for Box<T> { fn w(&self) -> String { format!("w11({})", (**self).w()) } }
fn f(_: u8) {}
fn rd<'a, T: W + 'a>(x: T) -> String { let b: Rc<dyn W + 'a> = Rc::new(x); b.w() }
fn main() { let x: fn(u8) = f as fn(u8); println!("{}", rd(Box::new(x))); println!("{}", rd(x)); println!("{}", rd(D)); println!("{}", rd(Box::new(D))); }
