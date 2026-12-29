use std::rc::Rc; use std::ops::Deref;
#[derive(Clone, Debug)] struct L(i32); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
fn own(r: &Rc<Vec<L>>) -> Vec<L> { let mut v = Vec::clone(r); v.push(L(9)); v }
fn main() { let r = Rc::new(vec![L(1)]); let q = own(&r); println!("{} {} {}", r.len(), q.len(), Rc::strong_count(&r)); let s = Rc::new(String::from("a")); let mut t = String::clone(&s); t.push('b'); println!("{s} {t}"); let u = str::to_owned(&s); println!("{u} {}", Rc::clone(&s).deref()); }
