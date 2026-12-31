use std::cell::{Cell, UnsafeCell};
struct Pair { a: Cell<u32>, b: UnsafeCell<String>, l: UnsafeCell<[u16; 2]> }
enum E { Unit, One(Cell<u32>), Two { p: Pair, n: Cell<i8> }, Deep(Option<(Cell<u32>, UnsafeCell<String>)>) }
struct Holds { before: u8, e: E, o: Option<(Cell<u32>, UnsafeCell<String>)> }
fn two(n: u32, s: &str) -> E { E::Two { p: Pair { a: Cell::new(n), b: UnsafeCell::new(s.into()), l: UnsafeCell::new([n as u16, 9]) }, n: Cell::new(-(n as i8)) } }
fn deep(n: u32, s: &str) -> E { E::Deep(tup(n, s)) }
fn tup(n: u32, s: &str) -> Option<(Cell<u32>, UnsafeCell<String>)> { Some((Cell::new(n), UnsafeCell::new(s.into()))) }
unsafe fn see(e: *mut E) -> (*mut u32, *mut String) {
    match &*e { E::Two { p, .. } => (p.a.as_ptr(), p.b.get()), E::Deep(Some((c, s))) => (c.as_ptr(), s.get()), E::One(c) => (c.as_ptr(), std::ptr::null_mut()), _ => panic!() }
}
fn main() {
    unsafe {
        let u = UnsafeCell::new(two(1, "a"));
        let (n, s) = see(u.get());
        let l = match &*u.get() { E::Two { p, n } => (p.l.get(), n.as_ptr()), _ => return };
        *u.get() = two(2, "b");
        println!("{} {} {:?} {}", *n, *s, *l.0, *l.1);
        *n = 20; (*s).push('!');
        if let E::Two { p, .. } = &*u.get() { println!("{} {}", p.a.get(), *p.b.get()); }
        let old = u.get().replace(two(3, "c"));
        if let E::Two { p, .. } = &old { println!("{} {}, {} {}", p.a.get(), *p.b.get(), *n, *s); }
        let u = UnsafeCell::new(deep(1, "a"));
        let (n, s) = see(u.get());
        *u.get() = deep(2, "b");
        println!("{} {}", *n, *s);
        let u = UnsafeCell::new(E::One(Cell::new(4)));
        let (n, _) = see(u.get());
        *u.get() = E::One(Cell::new(5));
        println!("{}", *n);
        let h = UnsafeCell::new(Holds { before: 1, e: deep(1, "a"), o: tup(1, "x") });
        let (n, s) = see(&raw mut (*h.get()).e);
        let (m, t) = match &(*h.get()).o { Some((c, s)) => (c.as_ptr(), s.get()), None => return };
        (*h.get()).e = deep(6, "f");
        (*h.get()).o = tup(7, "g");
        println!("{} {} {} {}", *n, *s, *m, *t);
        *h.get() = Holds { before: 2, e: deep(8, "h"), o: tup(9, "i") };
        println!("{} {} {} {} {}", *n, *s, *m, *t, (*h.get()).before);
        let two = |n| Some((Cell::new(n), Cell::new(-(n as i8))));
        let v = [UnsafeCell::new(two(1)), UnsafeCell::new(two(2))];
        let (o, p) = (v[0].get(), v[1].get());
        let (m, t) = match &*p { Some((c, s)) => (c.as_ptr(), s.as_ptr()), None => return };
        *p = two(3);
        println!("{} {}", *m, *t);
        p.swap(o);
        println!("{} {}", *m, *t);
        let r = p.read();
        let (k, w) = match &r { Some((c, s)) => (c.as_ptr(), s.as_ptr()), None => return };
        p.write(two(4));
        println!("{} {} {} {}", *k, *w, *m, *t);
    }
}
