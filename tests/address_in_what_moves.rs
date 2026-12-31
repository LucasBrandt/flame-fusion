use std::cell::{Cell, RefCell, UnsafeCell};
struct S { n: u8, c: Cell<u32>, r: RefCell<u16>, o: Option<(Cell<u8>, u8)>, t: [(Cell<u8>, u8); 2] }
fn s(n: u32) -> S { let b = n as u8; S { n: b, c: Cell::new(n), r: RefCell::new(n as u16), o: Some((Cell::new(b), 0)), t: [(Cell::new(b), 0), (Cell::new(b + 1), 0)] } }
type P = (*mut u32, *mut u16, *mut u8, *mut u8);
fn at(s: &S) -> P { (s.c.as_ptr(), s.r.as_ptr(), s.o.as_ref().unwrap().0.as_ptr(), s.t[1].0.as_ptr()) }
unsafe fn show(what: &str, p: P, q: P) { unsafe { println!("{what} {} {} {} {} | {} {} {} {}", *p.0, *p.1, *p.2, *p.3, *q.0, *q.1, *q.2, *q.3); } }
fn main() {
    unsafe {
        let (a, b) = (UnsafeCell::new(s(1)), UnsafeCell::new(s(5)));
        let (a, b) = (a.get(), b.get());
        let (p, q) = (at(&*a), at(&*b));
        show("start", p, q);
        std::ptr::swap(a, b);
        show("ptr::swap", p, q);
        std::mem::swap(&mut *a, &mut *b);
        show("mem::swap", p, q);
        let old = std::mem::replace(&mut *a, s(9));
        show("mem::replace", p, q);
        println!("{} {}", old.n, old.c.get());
        std::mem::swap(&mut (*a).o, &mut (*b).o);
        std::mem::swap(&mut (*a).t, &mut (*b).t);
        show("fields", p, q);
        *p.0 = 100; *p.2 = 101; *q.3 = 102;
        println!("{} {:?} {:?} {}", (*a).c.get(), (*a).o, (*b).t, (*b).r.borrow());

        let l = UnsafeCell::new([s(1), s(2), s(3)]);
        let l = l.get();
        let (p, q) = (at(&(&*l)[0]), at(&(&*l)[2]));
        (&mut *l).swap(0, 2);
        show("list", p, q);
        (&mut *l).reverse();
        show("reverse", p, q);
        (&mut *l).rotate_left(1);
        show("rotate", p, q);
        std::ptr::swap(l.cast::<S>(), l.cast::<S>().add(2));
        show("items", p, q);

        let (x, y) = (RefCell::new(s(1)), RefCell::new(s(5)));
        let (p, q) = (at(&*x.as_ptr()), at(&*y.as_ptr()));
        x.swap(&y);
        show("RefCell", p, q);
        let (x, y) = (Cell::new((Cell::new(1), 0)), Cell::new((Cell::new(5), 0)));
        let (p, q) = ((*x.as_ptr()).0.as_ptr(), (*y.as_ptr()).0.as_ptr());
        x.swap(&y);
        println!("Cell {} {}", *p, *q);
        let z = Cell::new(Some((Cell::new(1), 0)));
        let p = (*z.as_ptr()).as_ref().unwrap().0.as_ptr();
        z.set(Some((Cell::new(3), 0)));
        println!("set {}", *p);
        z.replace(Some((Cell::new(4), 0)));
        println!("replace {}", *p);
    
        let v = UnsafeCell::new(Vec::with_capacity(9));
        let v = v.get();
        (*v).extend([s(4), s(2), s(9), s(7)]);
        let (p, q) = (at(&(&*v)[0]), at(&(&*v)[2]));
        (*v).sort_by_key(|x| x.c.get());
        show("sort_by_key", p, q);
        (*v).sort_by(|x, y| y.n.cmp(&x.n));
        show("sort_by", p, q);
        println!("{}", (*v).remove(1).n);
        show("remove", p, q);
        (*v).insert(1, s(30));
        show("insert", p, q);
        println!("{}", (*v).swap_remove(0).n);
        show("swap_remove", p, q);
        (*v).retain(|x| x.n != 30);
        println!("retain {} {}", *p.0, (*v).len());
    }
}
