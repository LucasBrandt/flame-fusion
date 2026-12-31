use std::cell::RefCell; use std::panic::{catch_unwind, AssertUnwindSafe}; use std::rc::Rc;
#[derive(Debug, Clone)]
struct Tup(i32, RefCell<i32>);
#[derive(
    PartialEq,
      Clone, Debug)]
enum E<T> { A { a: RefCell<T>, b: u8 }, B(Vec<RefCell<T>>), C }
#[derive(Clone)] struct G<T> { x: T, y: Option<T> }
#[derive(Clone)] struct Rcd { r: Rc<RefCell<i32>>, t: Tup }
#[derive(Clone)] struct Deep(Vec<Tup>);
macro_rules! mk { ($n:ident) => { #[derive(Clone)] struct $n(RefCell<u8>); } }
mk!(M);
struct Own(RefCell<i32>);
impl Clone for Own { fn clone(&self) -> Self { Own(self.0.clone()) } }
#[derive(Clone)] struct HasOwn { o: Own }
fn go(f: impl FnOnce()) { let r = catch_unwind(AssertUnwindSafe(f)); println!("{}", r.is_err()); }
fn gen<T: Clone>(t: &T) -> T { t.clone() }
fn main() {
    let t = Tup(1, RefCell::new(2)); { let _g = t.1.borrow_mut(); go(|| { let _ = t.clone(); }); go(|| { gen(&t); }); let f = Clone::clone; go(|| { let _: Tup = f(&t); }); }
    println!("{:?}", t.clone());
    let e = E::A { a: RefCell::new(1), b: 2 }; if let E::A { a, b } = &e { let _g = a.borrow_mut(); go(|| { let _ = e.clone(); }); println!("{b}"); }
    let e = E::B(vec![RefCell::new("x")]); if let E::B(v) = &e { let _g = v[0].borrow_mut(); go(|| { let _ = e.clone(); }); } let _ = E::<u8>::C.clone();
    let g = G { x: RefCell::new(1), y: None }; { let _g = g.x.borrow_mut(); go(|| { let _ = g.clone(); }); } let g = G { x: RefCell::new(1), y: Some(RefCell::new(2)) }; { let _g = g.y.as_ref().unwrap().borrow_mut(); go(|| { let _ = g.clone(); }); go(|| { let _ = gen(&g.y); }); }
    let r = Rcd { r: Rc::new(RefCell::new(1)), t: Tup(1, RefCell::new(1)) }; { let _g = r.r.borrow_mut(); go(|| { let _ = r.clone(); }); } { let _g = r.t.1.borrow_mut(); go(|| { let _ = r.clone(); }); }
    let d = Deep(vec![Tup(1, RefCell::new(3))]); { let _g = d.0[0].1.borrow_mut(); go(|| { let _ = d.clone(); }); go(|| { let _ = d.0.clone(); }); }
    let m = M(RefCell::new(1)); { let _g = m.0.borrow_mut(); go(|| { let _ = m.clone(); }); }
    let h = HasOwn { o: Own(RefCell::new(1)) }; { let _g = h.o.0.borrow_mut(); go(|| { let _ = h.clone(); }); let v = vec![&h]; go(|| { let _: Vec<HasOwn> = v.iter().map(|x| (*x).clone()).collect(); }); }
    let c = RefCell::new(5); { let _g = c.borrow_mut(); go(|| { gen(&c); }); let o = Some(&c); go(|| { let _ = o.cloned(); }); let l = [&c]; go(|| { let _: Vec<RefCell<i32>> = l.iter().map(|x| RefCell::clone(x)).collect(); }); }
    let v = vec![RefCell::new(1), RefCell::new(2)]; { let _g = v[1].borrow_mut(); go(|| { let _ = v.to_vec(); }); go(|| { let mut w = Vec::new(); w.extend_from_slice(&v); }); }
}
