use std::cell::Cell;
struct G<T, F: FnOnce(T), S: Strat = Al> { v: std::mem::ManuallyDrop<T>, f: std::mem::ManuallyDrop<F>, s: std::marker::PhantomData<fn(S) -> S> } trait Strat { fn should() -> bool; } struct Al; impl Strat for Al { fn should() -> bool { true } } struct Never; impl Strat for Never { fn should() -> bool { false } }
fn guard<T, F: FnOnce(T)>(v: T, f: F) -> G<T, F, Al> { G { v: std::mem::ManuallyDrop::new(v), f: std::mem::ManuallyDrop::new(f), s: std::marker::PhantomData } } fn never<T, F: FnOnce(T)>(v: T, f: F) -> G<T, F, Never> { G { v: std::mem::ManuallyDrop::new(v), f: std::mem::ManuallyDrop::new(f), s: std::marker::PhantomData } }
impl<T, F: FnOnce(T), S: Strat> Drop for G<T, F, S> { fn drop(&mut self) { let (v, f) = unsafe { (std::ptr::read(&*self.v), std::ptr::read(&*self.f)) }; if S::should() { f(v) } } }
fn main() {
    let vd = Cell::new(0); let v = guard((), |()| vd.set(1 + vd.get())); let cd = Cell::new(0); let c = guard((), |()| cd.set(1 + cd.get())); let cl = Cell::new(0);
    let g = never(v, |v| { drop(v); drop(c); cl.set(1 + cl.get()) }); println!("{} {} {}", vd.get(), cd.get(), cl.get()); drop(g); println!("{} {} {}", vd.get(), cd.get(), cl.get());
}
