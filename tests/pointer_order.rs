use std::cell::RefCell; use std::rc::Rc;
enum E { A(Rc<RefCell<String>>, std::collections::HashMap<i32, i32>), End(isize) } #[derive(Clone, Copy)] struct Cu { p: *const E }
impl PartialEq for Cu { fn eq(&self, o: &Self) -> bool { self.p == o.p } } impl PartialOrd for Cu { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { self.p.partial_cmp(&o.p) } }
fn main() { let b: Box<[E]> = vec![E::A(Rc::new(RefCell::new("x".into())), Default::default()), E::End(1), E::End(2)].into_boxed_slice(); let a = Cu { p: &b[0] }; let c = Cu { p: unsafe { a.p.add(2) } }; println!("{} {} {} {:?}", a < c, c > a, a == a, a.partial_cmp(&c)); if let E::End(n) = unsafe { &*c.p } { println!("{n}"); } if let E::A(s, _) = &b[0] { println!("{}", s.borrow()); } println!("{:?}", c.p.cmp(&a.p)); }
