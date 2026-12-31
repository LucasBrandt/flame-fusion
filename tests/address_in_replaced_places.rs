use std::cell::{Cell, OnceCell, RefCell, UnsafeCell};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
struct S { n: u8, c: Cell<u32>, r: RefCell<u16>, a: AtomicU32 }
fn s(n: u32) -> S { S { n: n as u8, c: Cell::new(n), r: RefCell::new(n as u16), a: AtomicU32::new(n) } }
struct T { s: S, l: [S; 2] }
fn t(n: u32) -> T { T { s: s(n), l: [s(n + 1), s(n + 2)] } }
static mut G: (S, u8) = (S { n: 0, c: Cell::new(0), r: RefCell::new(0), a: AtomicU32::new(0) }, 1);
type P = (*mut u32, *mut u16, *mut u32);
fn at(s: &S) -> P { (s.c.as_ptr(), s.r.as_ptr(), s.a.as_ptr()) }
unsafe fn show(what: &str, p: P) { unsafe { println!("{what} {} {} {}", *p.0, *p.1, *p.2); } }
fn main() {
    unsafe {
        let u = UnsafeCell::new(t(1));
        let b = u.get();
        let (p, q) = (at(&(*b).s), at(&(&(*b).l)[1]));
        let far = (p.0 as usize - b as usize, q.0 as usize - b as usize);
        (*b).s = s(10);
        show("field", p);
        (*b).l = [s(20), s(21)];
        show("list", q);
        (*b).l[1] = s(22);
        show("item", q);
        b.write(t(30));
        show("write", p); show("write", q);
        let old = b.replace(t(40));
        show("replace", p); show("replace", q);
        println!("{} {}", old.s.c.get(), old.l[1].a.load(Relaxed));
        let o = UnsafeCell::new(t(50));
        std::ptr::swap(b, o.get());
        show("swap", p); show("swap", q);
        println!("{}", (*o.get()).s.c.get());
        *p.0 = 7; *q.2 = 8; *p.1 = 9;
        println!("{} {} {}", (*b).s.c.get(), (&(*b).l)[1].a.load(Relaxed), (*b).s.r.borrow());
        println!("{}", far == (p.0 as usize - b as usize, q.0 as usize - b as usize));

        let c = Cell::new((Cell::new(1u32), 2u8));
        let p = (*c.as_ptr()).0.as_ptr();
        c.set((Cell::new(5), 3));
        println!("set {}", *p);
        let old = c.replace((Cell::new(6), 3));
        println!("{} {}", *p, old.0.get());
        *p = 60;
        println!("{}", c.into_inner().0.get());

        let r = RefCell::new((s(1), 1));
        let p = at(&(*r.as_ptr()).0);
        *r.borrow_mut() = (s(2), 1);
        show("borrow_mut", p);
        r.borrow_mut().0 = s(3);
        show("borrow_mut", p);
        let old = r.replace((s(4), 5));
        show("replace", p);
        println!("{}", old.0.n);

        let g = &raw mut G;
        let p = at(&(*g).0);
        G.0 = s(5);
        show("static", p);
        G = (s(6), 1);
        show("static", p);
        (*g).0 = s(7);
        show("static", p);

        let h = Box::into_raw(Box::new([t(1), t(2)]));
        let p = at(&(&(*h))[1].s);
        (*h)[1].s = s(3);
        show("heap", p);
        (*h)[1] = t(4);
        show("heap", p);
        h.write([t(5), t(6)]);
        show("heap", p);
        h.cast::<T>().add(1).write(t(8));
        show("heap", p);
        drop(Box::from_raw(h));

        let o = UnsafeCell::new((OnceCell::from(5u8), 1u8));
        (*o.get()).0 = OnceCell::new();
        println!("{:?}", (*o.get()).0);
    }
}
