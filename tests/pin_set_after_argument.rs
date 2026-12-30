use std::ops::{Deref, DerefMut};
use std::pin::Pin;
struct Own<T>(Box<T>);
impl<T> Deref for Own<T> {
    type Target = T;
    fn deref(&self) -> &T {
        println!("deref");
        &self.0
    }
}
impl<T> DerefMut for Own<T> {
    fn deref_mut(&mut self) -> &mut T {
        println!("deref_mut");
        &mut self.0
    }
}
fn main() {
    let mut n = Pin::new(Own(Box::new(7)));
    n.set(8);
    println!("A {}", *n);
    n.set(*n + 1);
    println!("B {}", *n);
    *n = 3;
    println!("C {}", *n);
    *n += 1;
    println!("D {}", n.as_ref().get_ref());
    let m = n.as_mut();
    *m.get_mut() = 12;
    println!("E {}", *n);
    n.as_mut().set(1);
    println!("F {}", *n);
    let v = *n.as_mut().get_mut() + {
        println!("arg");
        1
    };
    println!("G {v}");
}
