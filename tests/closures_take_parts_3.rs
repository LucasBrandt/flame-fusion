use std::collections::*; use std::rc::Rc; use std::cell::RefCell;
#[derive(Debug, Clone)] struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } } #[derive(Debug, Clone)] struct S { a: L, b: L, v: Vec<i32>, n: i32, o: Option<L> } fn s(x: &'static str) -> S { S { a: L(x), b: L("b"), v: vec![1, 2, 3], n: 1, o: Some(L("o")) } } struct D { x: L, y: i32 } impl Drop for D { fn drop(&mut self) { println!("D {}", self.y) } }
impl S { fn len(&self) -> usize { self.v.len() } fn push(&mut self, i: i32) { self.v.push(i) } fn eat(self) -> i32 { self.n } }
fn main() {
 println!("1"); { let mut t = s("1"); let mut inc = || t.n += 1; inc(); inc(); let mut p = || t.v.push(9); p(); println!("{} {:?}", t.n, t.v); let q = || drop(t.a); println!("b4 {}", t.b.0); q(); println!("af {}", t.b.0); }
 println!("2"); { let t = s("2"); let c = move || t.v.iter().sum::<i32>() + t.n; println!("{} {}", c(), t.a.0); drop(c); println!("x"); }
 println!("3"); { let t = s("3"); let c = move || t.len(); println!("{}", c()); println!("x"); }
 println!("4"); { let mut t = s("4"); let mut c = move || { t.push(4); t.v.len() }; println!("{} {}", c(), c()); }
 println!("5"); { let t = s("5"); let c = move || t.eat(); println!("{}", c()); println!("x"); }
 println!("6"); { let t = Rc::new(s("6")); let c = { let t = t.clone(); move || println!("{}", t.a.0) }; c(); println!("{}", Rc::strong_count(&t)); drop(c); println!("{}", Rc::strong_count(&t)); }
 println!("7"); { let t = D { x: L("dx"), y: 3 }; let c = move || println!("{}", t.y); println!("m"); c(); drop(t); println!("x"); }
 println!("8"); { let t = D { x: L("dx"), y: 4 }; let c = move || println!("{}", t.x.0); c(); drop(c); println!("x"); }
 println!("9"); { let t = (s("9"), 5); let c = move || { let n = &t.0.a; println!("{}", n.0) }; println!("{}", t.1); drop(t.0.b); c(); }
 println!("10"); { let mut t = Box::new(s("10")); let c = move || println!("{}", t.a.0); c(); t = Box::new(s("10b")); println!("{}", t.a.0); }
 println!("11"); { let t = s("11"); let r = &t; let c = move || println!("{}", r.a.0); c(); println!("{}", t.n); drop(t); }
 println!("12"); { let mut t = s("12"); let r = &mut t; let mut c = move || { r.n += 5; r.b = L("nb"); }; c(); println!("{} {}", t.n, t.b.0); }
 println!("13"); { let t = s("13"); let f: Box<dyn Fn() -> i32> = Box::new(move || t.n); println!("{}", f()); drop(f); println!("{}", t.a.0); }
 println!("14"); { let t = s("14"); let c = move || { if let Some(ref l) = t.o { println!("{}", l.0) } }; println!("{}", t.b.0); c(); drop(c); println!("x"); }
 println!("15"); { let t = s("15"); let c = || { let S { a, .. } = t; a }; let a = c(); println!("{} {}", a.0, t.b.0); }
 println!("16"); { let v = vec![s("16"), s("16b")]; let n: Vec<L> = v.into_iter().map(|S { a, .. }| a).collect(); println!("{}", n.len()); }
 println!("17"); { let t = s("17"); let h = std::thread::spawn(move || { println!("{}", t.a.0); t.n }); println!("{}", h.join().unwrap()); println!("{}", t.b.0); }
 println!("18"); { let w = RefCell::new(s("18")); let c = || w.borrow_mut().n += 1; c(); c(); println!("{}", w.borrow().n); let t = w.into_inner(); let (x, y) = (move || t.n, 3); println!("{} {}", x(), y); }
 println!("19"); { let t = [s("19"), s("19b")]; let c = move || println!("{}", t[0].a.0); c(); println!("x"); } println!("20"); { let mut m = HashMap::new(); m.insert(1, s("20")); let c = move |k| m.remove(&k).map(|S { b, .. }| b); let mut c = c; let r = c(1); println!("{:?}", r); }
 println!("21"); { let mut t = s("21"); let c = move || { let S { v, n, .. } = &t; v.len() as i32 + n }; println!("{}", c()); println!("x"); t = s("21b"); println!("{}", t.a.0); } println!("22"); { let t = s("22"); let c = move || { let d = move || t.n + 1; d() }; println!("{} {}", c(), t.a.0); } println!("23"); { let t = (L("a"), L("b"), L("c")); let c = move || { let _x = &t.1; }; c(); println!("m"); }
}
