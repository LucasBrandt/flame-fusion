// A Box behind a DerefMut of the program's, in a program where a number in a Box keeps its address when the Box moves:
// changing what is in there calls deref_mut on the way, looking at it calls deref.
use std::ops::{Deref, DerefMut};
use std::pin::Pin;

struct Mine<T>(T);

impl<T> Deref for Mine<T> {
    type Target = T;
    fn deref(&self) -> &T {
        println!("to look");
        &self.0
    }
}

impl<T> DerefMut for Mine<T> {
    fn deref_mut(&mut self) -> &mut T {
        println!("to change");
        &mut self.0
    }
}

struct Keeps {
    b: Box<i32>,
}

fn main() {
    let mut b = Box::new(5);
    let p: *mut i32 = &mut *b;
    let k = Keeps { b };
    unsafe { *p += 1 };
    println!("{}", k.b);

    let mut o: Mine<Pin<Box<Option<i32>>>> = Mine(Box::pin(Some(3)));
    o.set(Some(4));
    println!("{:?}", *o);
    println!("{}", o.is_some());
    let mut t = Mine(Box::new(Some(3)));
    println!("{:?}", t.take());
    println!("{:?} {:?}", t.replace(8), t.0);
    println!("{:?}", t.as_ref());
    if let Some(x) = t.as_mut() {
        *x += 1;
    }
    println!("{:?}", t.0);
}
