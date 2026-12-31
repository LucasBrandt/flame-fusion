use std::cell::{Cell, UnsafeCell};
struct S { c: Cell<u32>, t: (Cell<u8>, u8) }
struct D { c: Cell<u32> }
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.c.get()); } }
fn s(n: u32) -> S { S { c: Cell::new(n), t: (Cell::new(n as u8), 0) } }
fn d(n: u32) -> D { D { c: Cell::new(n) } }
struct W { f: S, a: [Cell<u16>; 2], o: (Option<Cell<u32>>, Cell<u32>), d: D }
fn main() {
    let u = UnsafeCell::new([s(1), s(2)]);
    unsafe {
        let (p, q) = ((&*u.get())[1].c.as_ptr(), (&*u.get())[1].t.0.as_ptr());
        (*u.get())[1] = s(5);
        println!("A {} {}", *p, *q);
        *p = 6;
        println!("A {}", (&*u.get())[1].c.get());
        *u.get() = [s(7), s(8)];
        println!("A {} {}", *p, *q);
    }
    let m = UnsafeCell::new([[Cell::new(1u8), Cell::new(2)], [Cell::new(3), Cell::new(4)]]);
    unsafe {
        let p = (&*m.get())[1][0].as_ptr();
        (*m.get())[1] = [Cell::new(5), Cell::new(6)];
        println!("B {}", *p);
        (*m.get())[1][0] = Cell::new(9);
        println!("B {}", *p);
    }
    let w = UnsafeCell::new(W { f: s(1), a: [Cell::new(1), Cell::new(2)], o: (Some(Cell::new(1)), Cell::new(2)), d: d(1) });
    unsafe {
        let r = &*w.get();
        let (a, b, c, e, g) = (r.f.t.0.as_ptr(), r.a[1].as_ptr(), r.o.0.as_ref().unwrap().as_ptr(), r.o.1.as_ptr(), r.d.c.as_ptr());
        (*w.get()).f = s(11);
        (*w.get()).a = [Cell::new(12), Cell::new(13)];
        (*w.get()).o = (Some(Cell::new(14)), Cell::new(15));
        (*w.get()).d = d(16);
        println!("C {} {} {} {} {}", *a, *b, *c, *e, *g);
        *w.get() = W { f: s(21), a: [Cell::new(22), Cell::new(23)], o: (Some(Cell::new(24)), Cell::new(25)), d: d(26) };
        println!("C {} {} {} {} {}", *a, *b, *c, *e, *g);
    }
    let l = UnsafeCell::new([d(1), d(2)]);
    unsafe {
        let p = (&*l.get())[0].c.as_ptr();
        (*l.get())[0] = d(3);
        println!("D {}", *p);
    }
    let v = UnsafeCell::new([vec![1u8], vec![2]]);
    unsafe { (*v.get())[0] = vec![3]; println!("E {:?}", *v.get()); }
}
