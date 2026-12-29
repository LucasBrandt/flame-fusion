use std::rc::Rc; use std::panic::*;
struct S(Rc<()>); impl Clone for S { fn clone(&self) -> S { if Rc::strong_count(&self.0) == 7 { panic!("no") } S(self.0.clone()) } }
fn main() { let c = Rc::new(()); let d = c.clone(); let r = catch_unwind(move || { let _ = (S(d.clone()), S(d.clone()), S(d.clone()), S(d)).clone(); }); println!("{} {}", r.is_err(), Rc::strong_count(&c)); let d = c.clone(); let r = catch_unwind(move || { let _ = [S(d.clone()), S(d.clone()), S(d.clone()), S(d)].clone(); }); println!("{} {}", r.is_err(), Rc::strong_count(&c)); }
