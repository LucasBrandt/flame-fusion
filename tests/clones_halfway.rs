use std::rc::Rc; use std::panic::*; use std::collections::*;
struct S(Rc<()>, u32); impl Clone for S { fn clone(&self) -> S { if self.1 == 3 { panic!("no") } S(self.0.clone(), self.1) } }
fn n(r: &Rc<()>, f: impl FnOnce()) { let _ = catch_unwind(AssertUnwindSafe(f)); println!("{}", Rc::strong_count(r)); }
fn main() { let r = Rc::new(()); let s = |i| S(r.clone(), i); let v = vec![s(1), s(2), s(3), s(4)]; n(&r, || { let _ = v.clone(); }); let a = [s(1), s(3)]; n(&r, || { let _ = a.clone(); }); let t = (s(1), s(2), s(3)); n(&r, || { let _ = t.clone(); });
 let q: VecDeque<S> = vec![s(1), s(3)].into(); n(&r, || { let _ = q.clone(); }); n(&r, || { let _: Vec<S> = v.iter().cloned().collect(); }); n(&r, || { let _ = vec![s(3); 2]; }); n(&r, || { let mut w = vec![s(9)]; w.extend_from_slice(&v); }); }
