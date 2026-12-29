// Cloning a reference gives the same reference where what it leads to has no Clone, or only a T is known.
use std::any::type_name_of_val as n;
struct No(u8);
#[derive(Clone)] struct Yes(u8);
trait Tr { fn a(&self) -> u8; } impl Tr for No { fn a(&self) -> u8 { self.0 } }
fn g<T: Clone>(x: T) -> T { x.clone() }
fn h<T: Clone>(x: &T) -> T { x.clone() }
fn at<T: Clone>(x: T, f: impl Fn(&T) -> usize) -> bool { let y = x.clone(); f(&x) == f(&y) }
fn main() {
    let a = No(1); let b = Yes(2); let v = vec![1u8, 2, 3]; let s = "abc".to_string();
    println!("{} {}", n(&(&a).clone()), n(&(&b).clone()));
    println!("{} {}", n(&(&v[..]).clone()), n(&(&v).clone()));
    println!("{} {} {}", n(&g(&v[..])), n(&g(&v)), n(&g(&b)));
    println!("{} {} {}", n(&h(&&v[..])), n(&h(&v)), n(&h(&&v)));
    let d: &dyn Tr = &a; println!("{}", d.clone().a());
    println!("{} {} {}", at(&v[1..], |x| x.as_ptr() as usize), at(&v, |x| x.as_ptr() as usize), at(v.clone(), |x| x.as_ptr() as usize));
    println!("{} {}", at(&b, |x| *x as *const Yes as usize), at(&s[1..], |x| x.as_ptr() as usize));
    println!("{}", (&v[1..]).clone().as_ptr() as usize - v.as_ptr() as usize);
    println!("{}", n(&(&&v[..]).clone()));
}
