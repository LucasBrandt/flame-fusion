// AssertUnwindSafe with constants, types, pointers, dyn Any and drops.
use std::panic::{catch_unwind, AssertUnwindSafe};

trait Mk { const ID: u32; type Out; fn mk() -> Self; fn out(&self) -> Self::Out; fn bump(&mut self); fn eat(self) -> Self::Out; }
impl Mk for i32 { const ID: u32 = 1; type Out = i32; fn mk() -> i32 { 5 } fn out(&self) -> i32 { *self } fn bump(&mut self) { *self += 1 } fn eat(self) -> i32 { self } }
impl Mk for String { const ID: u32 = 2; type Out = usize; fn mk() -> String { "s".into() } fn out(&self) -> usize { self.len() } fn bump(&mut self) { self.push('!') } fn eat(self) -> usize { self.len() * 10 } }
impl<T: Mk> Mk for AssertUnwindSafe<T> { const ID: u32 = 100 + T::ID; type Out = Option<T::Out>; fn mk() -> Self { AssertUnwindSafe(T::mk()) } fn out(&self) -> Self::Out { Some(self.0.out()) } fn bump(&mut self) { self.0.bump(); self.0.bump() } fn eat(self) -> Self::Out { Some(self.0.eat()) } }
fn all<T: Mk>() -> (u32, T::Out) where T::Out: std::fmt::Debug { let mut t = T::mk(); t.bump(); (T::ID, t.out()) }
struct Hold<F> { f: AssertUnwindSafe<F>, n: AssertUnwindSafe<Vec<i32>> }
trait Run { fn run(self) -> Result<i32, String>; }
impl<F: FnOnce() -> i32> Run for AssertUnwindSafe<F> { fn run(self) -> Result<i32, String> { catch_unwind(self).map_err(|e| e.downcast_ref::<&str>().unwrap().to_string()) } }
fn main() {  more();
    println!("{:?} {:?} {:?} {:?}", all::<i32>(), all::<AssertUnwindSafe<i32>>(), all::<String>(), all::<AssertUnwindSafe<String>>());
    println!("{:?} {:?}", AssertUnwindSafe(String::from("abc")).eat(), "abc".to_string().eat());
    let mut m = AssertUnwindSafe(3); m.bump(); println!("{} {}", *m, m.0); *m += 5; println!("{}", m.out().unwrap());
    let mut c = 0; println!("{:?}", catch_unwind(AssertUnwindSafe(|| { c += 1; c * 2 })).unwrap()); println!("{c}");
    println!("{:?}", AssertUnwindSafe(|| 4).run());
    let mut h = Hold { f: AssertUnwindSafe(|x: i32| x + 1), n: AssertUnwindSafe(vec![1]) }; h.n.push(2); println!("{} {} {:?}", (h.f)(3), h.n.len(), h.n.iter().sum::<i32>());
    let mut w = AssertUnwindSafe(String::from("q")); w.bump(); w.push('z'); println!("{} {}", w.as_str(), w.len());
    let mut v = vec![AssertUnwindSafe(1), AssertUnwindSafe(2)]; for x in v.iter_mut() { x.bump(); } println!("{:?}", v.iter().map(|x| x.out()).collect::<Vec<_>>()); let r = &mut v[0]; r.bump(); println!("{}", v[0].0);
}
#[allow(dead_code)] fn more() {
    use std::any::{Any, TypeId}; println!("{} {}", TypeId::of::<AssertUnwindSafe<i32>>() == TypeId::of::<i32>(), std::any::type_name::<AssertUnwindSafe<i32>>());
    let b: Box<dyn Any> = Box::new(AssertUnwindSafe(3)); println!("{:?} {:?}", b.downcast_ref::<i32>(), b.downcast_ref::<AssertUnwindSafe<i32>>().map(|x| x.0));
    let mut a = [AssertUnwindSafe(1u16), AssertUnwindSafe(2)]; let p = a.as_mut_ptr(); unsafe { (*p.add(1)).0 = 7; std::ptr::swap(p, p.add(1)); p.write(AssertUnwindSafe(9)); } println!("{} {} {}", a[0].0, a[1].0, size_of_val(&a));
    struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0) } } let d = AssertUnwindSafe(D(1)); let e = d; println!("{}", e.0.0); let D(ref x) = e.0; println!("{x}"); let i = AssertUnwindSafe(D(2)).0; drop(i); println!("end");
    let c = std::cell::RefCell::new(1); let r = AssertUnwindSafe(&c); *r.borrow_mut() += 1; println!("{}", c.borrow());
}
