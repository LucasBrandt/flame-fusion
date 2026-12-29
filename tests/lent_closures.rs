// A closure lent to somebody who calls it once.
trait Pn: Iterator { fn pn<F>(&mut self, f: F) -> Option<Self::Item> where Self: Sized, F: FnOnce(&Self::Item) -> bool; }
struct Pb<I: Iterator> { t: Option<I::Item>, i: I } impl<I: Iterator> Iterator for Pb<I> { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { self.t.take().or_else(|| self.i.next()) } }
impl<I: Iterator> Pn for Pb<I> { fn pn<F>(&mut self, accept: F) -> Option<I::Item> where F: FnOnce(&I::Item) -> bool { if let Some(r) = self.next() { if !accept(&r) { self.t = Some(r); return None; } Some(r) } else { None } } }
impl<'a, I: Pn> Pn for &'a mut I { fn pn<F>(&mut self, f: F) -> Option<Self::Item> where F: FnOnce(&Self::Item) -> bool { (*self).pn(f) } }
struct Tw<'a, I: Iterator, F> { i: &'a mut I, f: F } impl<'a, I: Pn, F: FnMut(&I::Item) -> bool> Iterator for Tw<'a, I, F> { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { self.i.pn(&mut self.f) } }
impl<'a, I: Pn, F: FnMut(&I::Item) -> bool> Pn for Tw<'a, I, F> { fn pn<G>(&mut self, g: G) -> Option<I::Item> where G: FnOnce(&I::Item) -> bool { let f = &mut self.f; self.i.pn(|r| f(r) && g(r)) } }
struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let d = D(1); let mut p = Pb { t: None, i: 0..10 }; let mut n = 0; let v: Vec<i32> = Tw { i: &mut p, f: |x: &i32| { n += d.0 as i32; *x < 3 } }.collect(); println!("{:?} {}", v, n); { let mut o = Tw { i: &mut p, f: |x: &i32| *x < 6 }; let w: Vec<i32> = Tw { i: &mut o, f: |x: &i32| *x != 5 }.collect(); println!("{:?}", w); } println!("{:?}", p.next()); let q = &p.i as *const _; println!("{}", std::ptr::eq(q, &p.i)); }
