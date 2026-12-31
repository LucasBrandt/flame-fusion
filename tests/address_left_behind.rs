#[derive(Debug, Clone)]
struct S { a: u32, l: [u8; 3], t: String }
fn keep(mut s: S, p: *mut S) -> S {
    let q = &raw mut s;
    println!("{}", p == q);
    unsafe { std::ptr::write(p, S { a: 9, l: [9; 3], t: "nine".into() }); }
    s.a += 1;
    s
}
struct Noisy(u8);
impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let mut s = S { a: 1, l: [1, 2, 3], t: "one".into() };
    let p = &raw mut s;
    let k = keep(s, p);
    println!("{k:?} {:?}", unsafe { &*p });
    unsafe { std::ptr::drop_in_place(p); }
    let mut v = vec![1, 2, 3];
    let p = &raw mut v;
    let w = v;
    println!("{} {}", p.cast_const() == &raw const w, w.len());
    unsafe { p.write(vec![4]); println!("{w:?} {:?}", *p); p.drop_in_place(); }
    let n = Noisy(1);
    let p = &raw const n;
    let m = Some(n);
    println!("{}", unsafe { (*p).0 });
    drop(m);
    let n = Noisy(2);
    let p = &raw const n;
    std::mem::forget(n);
    println!("{}", unsafe { (*p).0 });
    let n = Noisy(3);
    let p = &raw const n;
    let f = move || println!("in {}", n.0);
    f();
    println!("{}", unsafe { (*p).0 });
    for i in 4..6 {
        let n = Noisy(i);
        let p = &raw const n;
        if i == 4 { drop(n); } else { println!("{}", unsafe { (*p).0 }); }
    }
}
