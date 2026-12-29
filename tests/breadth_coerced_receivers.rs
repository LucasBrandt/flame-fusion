use std::borrow::Borrow;
use std::fmt;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::Arc;
struct Sl<T: ?Sized, F> { a: Vec<u8>, t: std::marker::PhantomData<(F, Box<T>)> }
impl<T: fmt::Debug + Default, F> fmt::Debug for Sl<T, F> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{:?} {} {:?}", self.a, std::any::type_name::<F>(), T::default()) } }
impl<T: Default, F> Sl<T, F> { fn len(&self) -> usize { self.a.len() + size_of::<T>() } }
struct Ow<T, F>(Sl<T, F>);
impl<T, F> Deref for Ow<T, F> { type Target = Sl<T, F>; fn deref(&self) -> &Sl<T, F> { &self.0 } }
impl<T: fmt::Debug + Default, F> fmt::Debug for Ow<T, F> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { Sl::fmt(self, f) } }
struct Inner<T>(std::cell::Cell<i32>, T);
impl<T> Inner<T> { fn remove(&self, n: i32) -> i32 { self.0.set(self.0.get() + n); self.0.get() } }
struct Li<T, B: Borrow<Inner<T>>> { event: B, t: std::marker::PhantomData<T> }
impl<T, B: Borrow<Inner<T>>> Drop for Li<T, B> { fn drop(&mut self) { let this = self; println!("{}", this.event.borrow().remove(5)); } }
fn go<T, B: Borrow<Inner<T>>>(l: &mut Li<T, B>) -> i32 { let e = &mut l.event; (*e).borrow().remove(1) }
fn main() {
    let o: Ow<u16, i64> = Ow(Sl { a: vec![1, 2], t: std::marker::PhantomData });
    println!("{:?} {} {}", o, Sl::len(&o), o.len());
    let a = Arc::new(Inner(std::cell::Cell::new(3), "x"));
    println!("{}", go(&mut Li { event: a.clone(), t: std::marker::PhantomData }));
    println!("{}", go(&mut Li { event: &*a, t: std::marker::PhantomData }));
    println!("{}", go(&mut Li { event: Rc::new(Inner(std::cell::Cell::new(7), 1)), t: std::marker::PhantomData }));
}
