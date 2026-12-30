use std::pin::Pin;
struct OptGuard<'a, T>(Pin<&'a mut Option<T>>, bool);
impl<'a, T> OptGuard<'a, T> {
    fn new(pin: Pin<&'a mut Option<T>>) -> Self { OptGuard(pin, false) }
    fn guard_mut(&mut self) -> (Option<Pin<&mut T>>, &mut bool) { (self.0.as_mut().as_pin_mut(), &mut self.1) }
}
impl<T> Drop for OptGuard<'_, T> { fn drop(&mut self) { if self.1 { self.0.set(None); } } }
#[derive(Debug)] enum E { A(u8), B }
#[derive(Debug)] struct S(u8);
struct D<T> { rx: Pin<Box<Option<T>>> }
impl<T: std::fmt::Debug> D<T> { fn go(&mut self) { println!("{:?}", self.rx); { let mut g = OptGuard::new(self.rx.as_mut()); let (x, c) = g.guard_mut(); *c = true; println!("{}", x.is_some()); } println!("{:?}", self.rx); 
 if let (Some(b), c) = OptGuard::new(self.rx.as_mut()).guard_mut() { println!("b"); } } }
fn main() { D { rx: Box::pin(Some(E::A(1))) }.go(); D { rx: Box::pin(None::<E>) }.go(); D { rx: Box::pin(Some(S(2))) }.go(); D::<S> { rx: Box::pin(None) }.go(); D { rx: Box::pin(Some(async { 2u8 })) }.rx.as_mut().set(None); }
