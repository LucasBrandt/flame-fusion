use std::cell::{Cell, UnsafeCell};
struct D { c: Cell<u32>, p: Cell<*mut u32>, name: &'static str }
impl Drop for D { fn drop(&mut self) { println!("drop {} {} {}", self.name, self.c.get(), self.p.get().is_null()); } }
fn d(name: &'static str, n: u32, p: *mut u32) -> D { D { c: Cell::new(n), p: Cell::new(p), name } }
struct Two { a: Option<D>, b: (D, u8), l: [D; 2] }
fn main() {
    let mut z = 0;
    let z = &raw mut z;
    let u = UnsafeCell::new(Two { a: Some(d("a", 1, z)), b: (d("b", 2, z), 0), l: [d("l0", 3, z), d("l1", 4, z)] });
    let t = u.get();
    unsafe {
        let r = &*t;
        for x in [r.a.as_ref().unwrap(), &r.b.0, &r.l[0], &r.l[1]] { x.p.set(x.c.as_ptr()); }
        let (a, b, l0, l1) = (r.a.as_ref().unwrap().p.get(), r.b.0.p.get(), r.l[0].p.get(), r.l[1].p.get());
        (*t).b.0 = d("b2", 12, z);
        println!("{}", *b);
        (*t).a = Some(d("a2", 11, z));
        println!("{}", *a);
        (*t).l[1] = d("l12", 14, z);
        println!("{}", *l1);
        (*t).l = [d("l03", 23, z), d("l13", 24, z)];
        println!("{} {}", *l0, *l1);
        *t = Two { a: Some(d("a4", 31, z)), b: (d("b4", 32, z), 0), l: [d("l04", 33, z), d("l14", 34, z)] };
        println!("{} {} {} {}", *a, *b, *l0, *l1);
        *l1 = 99;
        println!("{}", (*t).l.last().unwrap().c.get());
    }
}
