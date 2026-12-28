use std::cell::Cell;
#[derive(Clone)] struct Bump<'a>(&'a Cell<i32>); impl<'a> Drop for Bump<'a> { fn drop(&mut self) { self.0.set(self.0.get() + 1); } }
#[derive(Clone, Copy)] struct Cap<T = ()> { element: T } impl<T> Cap<T> { const fn new(element: T) -> Cap<T> { Cap { element } } fn simplify(self) -> Cap { Cap { element: () } } }
fn try_push<T>(t: T, full: bool) -> Result<(), Cap<T>> { if full { Err(Cap::new(t)) } else { drop(t); Ok(()) } }
fn main() { let c = Cell::new(0); let flag = &c;
 let r = try_push(vec![Bump(flag)], true); println!("{}", flag.get()); drop(r); println!("{}", flag.get());
 let r = try_push(Bump(flag), true); println!("{}", flag.get()); drop(r); println!("{}", flag.get());
 let _ = try_push(vec![Bump(flag), Bump(flag)], true); println!("{}", flag.get());
 if let Err(e) = try_push(vec![Bump(flag)], true) { let s = e.simplify(); println!("{} {:?}", flag.get(), s.element); } println!("{}", flag.get()); }
