// Still more: pointers to functions behind references, methods as values on cells in cells, tuples next to arrays,
// and an impl for a list of references next to one for a reference to a list.
#![allow(warnings)]

mod k9 {
trait W { fn w(&self) -> String; }
impl W for fn() -> i32 { fn w(&self) -> String { "fn".into() } } impl<T: W> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } } fn f() -> i32 { 1 } fn g<T: W>(x: T) -> String { x.w() }
pub fn main() { let g1 = f as fn() -> i32; let x = &g1; println!("{} {} {} {}", W::w(&g1), W::w(&x), W::w(&&x), W::w(&&&x)); println!("{} {} {} {}", g(g1), g(x), g(&x), g(&&x)); println!("{} {} {} {}", g1.w(), x.w(), (&x).w(), (&&x).w()); }
}

mod n2 {
trait W { fn w(&self) -> String; fn d(&self) -> String { format!("dflt {}", self.w()) } }
impl W for String { fn w(&self) -> String { "S".into() } } impl<T: W> W for [T; 1] { fn w(&self) -> String { "arr".into() } fn d(&self) -> String { "d arr".into() } } impl W for (String,) { fn w(&self) -> String { "tup".into() } }
pub fn main() { let t = (String::new(),); println!("{} {} {}", t.d(), [String::new()].d(), String::new().d()); let v: Vec<Box<dyn W>> = vec![Box::new(t), Box::new([String::new()])]; for x in &v { println!("{}", x.d()); } }
}

mod n3 {
trait W { fn w(&self) -> String; fn by(self) -> String where Self: Sized { self.w() } fn m(&mut self) -> String { "m".into() } }
impl W for u8 { fn w(&self) -> String { "u8".into() } } impl W for Vec<u8> { fn w(&self) -> String { "vec".into() } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("&mut {}", (**self).w()) } } impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
pub fn main() { let mut u = 2u8; let mut a = &mut u; let x = &mut a; println!("{}", Some(&x).map(<&mut &mut u8>::w).unwrap()); println!("{}", Some(&x).map(W::w).unwrap()); println!("{}", W::w(&x)); println!("{}", <&mut &mut u8 as W>::w(&x)); println!("{}", x.w()); println!("{}", (&x).by()); let mut x2 = x; println!("{}", Some(&mut x2).map(W::m).unwrap()); println!("{}", Some(x2).map(W::by).unwrap()); let mut v = vec![1u8]; let mut a = &mut v; let x = &mut a; println!("{}", Some(&x).map(<&mut &mut Vec<u8>>::w).unwrap()); println!("{}", x.w()); println!("{}", x.by()); }
}

mod n4 {
trait W { fn w(&self) -> String; fn by(self) -> String where Self: Sized; }
impl W for i64 { fn w(&self) -> String { "i64".to_string() } fn by(self) -> String { "by i64".into() } }
impl<T: W> W for [&T] { fn w(&self) -> String { "[&T]".to_string() } fn by(self) -> String where Self: Sized { "".into() } }
impl<T: W> W for &[T] { fn w(&self) -> String { "&[T]".to_string() } fn by(self) -> String where Self: Sized { let s: &[T] = self; format!("by {} {}", self.w(), s.w()) } }
impl<T: W> W for &T { fn w(&self) -> String { "&T".to_string() } fn by(self) -> String { "by &T".into() } }
fn f<T: W>(x: &[T]) -> String { x.w() }
pub fn main() { let a = 1i64; let l = [&a]; let x = &l[..]; println!("{} {} {}", x.by(), x.w(), f(x)); }
}

fn main() {
    k9::main();
    n2::main();
    n3::main();
    n4::main();
}
