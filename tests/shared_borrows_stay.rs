use std::sync::Arc; use std::rc::Rc; struct N(i32); impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }
struct S<'a> { m: Arc<Vec<(&'a N, u32)>>, own: Option<N> } struct T<'a> { r: Rc<(&'a N, N)>, v: Rc<[(&'a N, u8)]>, o: Rc<Option<&'a N>> }
fn go(n: &N) { let mut s = S { m: Arc::default(), own: Some(N(9)) }; Arc::make_mut(&mut s.m).push((n, 1)); let t = S { m: s.m.clone(), own: None }; drop(s); println!("{}", t.m[0].0.0); }
fn main() { let n = N(1); go(&n); println!("after"); { let t = T { r: Rc::new((&n, N(2))), v: Rc::from(vec![(&n, 3)]), o: Rc::new(Some(&n)) }; println!("{} {} {}", t.r.0.0, t.v.len(), t.o.is_some()); } println!("end {}", n.0); }
