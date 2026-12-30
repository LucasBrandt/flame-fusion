// `x.clone()` for a T that is a `&Rc<char>` copies the reference, which shows where both have a trait.
use std::rc::Rc;
trait W {
    fn w(&self) -> String;
}
impl W for char {
    fn w(&self) -> String {
        "char".into()
    }
}
impl<T: W + ?Sized> W for &T {
    fn w(&self) -> String {
        format!("&{}", (**self).w())
    }
}
impl<T: W + ?Sized> W for Box<T> {
    fn w(&self) -> String {
        format!("Box {}", (**self).w())
    }
}
impl<T: W + ?Sized> W for Rc<T> {
    fn w(&self) -> String {
        format!("Rc {}", (**self).w())
    }
}
fn all<T: W + Clone>(x: T) {
    let mut c = x.clone();
    println!("{}", c.w());
    let d = Clone::clone(&x);
    println!("{}", d.w());
    let e = T::clone(&x);
    println!("{}", e.w());
    let f = Some(&x).cloned();
    println!("{}", f.unwrap().w());
}
fn main() {
    all(&Box::new('c'));
    all(&'c');
    all(&Rc::new('c'));
    all(&&Rc::new('c'));
    all(&&Box::new('c'));
    all(&Box::new(&'c'));
    plainly();
    boxes();
}
fn plainly() {
    let a = Rc::new('c');
    let x = &a;
    let y = &x;
    println!("{}", Clone::clone(&x).w());
    println!("{}", <&Rc<char>>::clone(&x).w());
    println!("{}", <&Rc<char> as Clone>::clone(&x).w());
    println!("{}", Clone::clone(&y).w());
    println!("{}", Clone::clone(x).w());
    println!("{}", y.clone().w());
    println!("{}", (&y).clone().w());
    println!("{}", y.w());
    println!("{}", Clone::clone(&'c').w());
    println!("{}", Clone::clone(&&'c').w());
}
fn boxes() {
    let x = Box::new(&'c');
    let y = &x;
    println!("{}", x.clone().w());
    println!("{}", (&x).clone().w());
    println!("{}", y.clone().w());
    println!("{}", (&y).clone().w());
    println!("{}", Clone::clone(&x).w());
    println!("{}", Box::clone(&x).w());
}
