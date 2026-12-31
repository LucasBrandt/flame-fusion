// A guard as a `dyn Deref` and `dyn DerefMut`.
use std::cell::RefCell; use std::ops::{Deref, DerefMut};
fn pick(a: bool, c: &RefCell<i32>) -> Box<dyn Deref<Target = i32> + '_> { if a { Box::new(c.borrow()) } else { Box::new(c.borrow_mut()) } }
fn first() { let c = RefCell::new(1); println!("{}", **pick(true, &c)); println!("{}", **pick(false, &c)); let x = **pick(false, &c); println!("{}", x + **pick(false, &c)); }
fn main() { first(); let c = RefCell::new(1); let mut b: Box<dyn DerefMut<Target = i32> + '_> = Box::new(c.borrow_mut()); let x = **b; **b = 9; let y = (**b).pow(2); println!("{} {} {}", x, y, **b); }
