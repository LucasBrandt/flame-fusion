// What `x.deref()`, `*v` and `*s` are; the argument of a question about a type is still worked out.
use std::any::type_name_of_val as n;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
struct W(String);
impl Deref for W { type Target = String; fn deref(&self) -> &String { println!("deref"); &self.0 } }
impl DerefMut for W { fn deref_mut(&mut self) -> &mut String { println!("deref_mut"); &mut self.0 } }
fn main() {
    let mut w = W("a".into());
    println!("1 {}", n((&w).deref()));
    println!("2 {}", n((&mut w).deref()));
    println!("3 {}", n((&mut w).deref_mut()));
    println!("4 {}", n((&&w).deref()));
    println!("5 {}", n((&&mut w).deref()));
    println!("6 {}", n((&mut &mut w).deref()));
    println!("7 {}", n((&mut &mut w).deref_mut()));
    let mut b = Box::new(1); 
    println!("8 {}", n((&b).deref()));
    println!("9 {}", n((&mut b).deref()));
    println!("10 {}", n((&mut b).deref_mut()));
    let mut r = Rc::new(1);
    println!("11 {}", n((&mut r).deref()));
    let mut v = vec![1u8];
    println!("12 {}", n((&v).deref()));
    println!("13 {}", n((&mut v).deref()));
    println!("14 {}", n((&mut v).deref_mut()));
    println!("15 {}", n((&&&v).deref()));
    let mut i = 5;
    println!("16 {}", n((&i).deref()));
    println!("17 {}", n((&mut i).deref()));
    println!("18 {}", n((&&mut i).deref()));
    let v = vec![1u8]; let s = String::from("a"); println!("{} {}", std::any::type_name_of_val(&*v), std::any::type_name_of_val(&*s)); 
    let f = || { println!("called"); &5 }; println!("{}", std::any::type_name_of_val(f())); println!("{}", std::mem::size_of_val(f())); }
