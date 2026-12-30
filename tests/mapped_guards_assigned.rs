// What is assigned through a mapped guard is in the RefCell.
use std::cell::*; use std::sync::*;
#[derive(Debug, Clone)] struct I { a: i32, v: Vec<i32> }
#[derive(Debug)] struct S { i: I, c: Cell<i32>, v: Vec<i32>, s: String, a: [i32; 2], t: (i32, i32) }
fn main() {
    let s = RefCell::new(S { i: I { a: 1, v: vec![] }, c: Cell::new(1), v: vec![1], s: "a".into(), a: [1, 2], t: (3, 4) });
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.i); *m = I { a: 2, v: vec![3] }; m.a += 1; m.v.push(4); }
    println!("{:?}", s);
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.v); *m = vec![7]; m.push(8); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.s); *m = "b".to_string(); m.push('c'); }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.a); *m = [5, 6]; m[0] = 9; }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.t); *m = (5, 6); m.0 = 9; }
    { let mut m = RefMut::map(s.borrow_mut(), |s| &mut s.c); *m = Cell::new(7); }
    println!("{:?}", s);
    { let (mut a, mut b) = RefMut::map_split(s.borrow_mut(), |s| (&mut s.i, &mut s.v)); *a = I { a: 9, v: vec![] }; std::mem::swap(&mut a.v, &mut *b); std::mem::take(&mut *b); }
    if let Ok(mut m) = RefMut::filter_map(s.borrow_mut(), |s| Some(&mut s.i)) { let old = std::mem::replace(&mut *m, I { a: 0, v: vec![1] }); println!("{:?}", old); }
    println!("{:?}", s);
    let m = Mutex::new(I { a: 1, v: vec![] }); *m.lock().unwrap() = I { a: 5, v: vec![6] }; let r = &m; r.lock().unwrap().a += 1; println!("{:?}", m.lock().unwrap());
    let c = RefCell::new(Cell::new(1)); *c.borrow_mut() = Cell::new(2); println!("{:?}", c);
}
