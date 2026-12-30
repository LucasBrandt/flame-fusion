// Ref::map to an Rc, a Cell or another RefCell.
use std::cell::*; use std::rc::Rc;
struct S { rc: Rc<i64>, c: Cell<i32>, r: RefCell<i32>, o: Option<Rc<i32>>, b: Box<i32>, m: std::sync::Mutex<i32>, n: i64 }
fn main() {
    let s = RefCell::new(S { rc: Rc::new(5), c: Cell::new(1), r: RefCell::new(2), o: Some(Rc::new(3)), b: Box::new(4), m: std::sync::Mutex::new(6), n: 7 });
    { let m = Ref::map(s.borrow(), |s| &s.rc); println!("{} {} {}", m, Rc::strong_count(&m), **m); }
    { let m = Ref::map(s.borrow(), |s| &s.c); println!("{:?} {}", m, m.get()); m.set(5); }
    { let m = Ref::map(s.borrow(), |s| &s.r); println!("{:?} {}", m, m.borrow()); *m.borrow_mut() += 1; }
    { let m = Ref::map(s.borrow(), |s| &s.o); println!("{:?} {}", m, m.is_some()); }
    { let m = Ref::map(s.borrow(), |s| &s.m); println!("{}", m.lock().unwrap()); *m.lock().unwrap() += 1; }
    { let m = Ref::map(s.borrow(), |s| &*s.b); println!("{}", *m + 1); }
    { let m = Ref::map(s.borrow(), |s| &s.n); println!("{}", *m + 1); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.rc); println!("{}", m); *Rc::make_mut(&mut m) += 1; *m = Rc::new(**m + 1); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.c); println!("{:?}", m); m.set(m.get() + 1); *m = Cell::new(9); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.r); *m.get_mut() += 4; println!("{:?}", m); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.o); *m = None; println!("{:?}", m); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut *s.b); *m += 1; println!("{:?}", m); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.n); *m += 1; println!("{:?}", m); }
    { let (a, b) = Ref::map_split(s.borrow(), |s| (&s.rc, &s.c)); println!("{} {:?}", a, b); }
    { let m = Ref::filter_map(s.borrow(), |s| Some(&s.rc)).ok().unwrap(); println!("{} {}", m, Rc::strong_count(&m)); }
    let s = s.borrow(); println!("{} {:?} {:?} {:?} {} {:?} {}", s.rc, s.c, s.r, s.o, s.b, s.m.lock().unwrap(), s.n);
}
