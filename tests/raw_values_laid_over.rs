// MaybeUninit and unions: copies are copies, and what is written into one that lies over something goes there.
use std::mem::MaybeUninit;
#[derive(Clone, Copy, Debug)] struct H<'a> { name: &'a str, n: u8 }
#[derive(Debug)] struct G { s: String }
unsafe fn de<'a, 'b, T>(s: &'a mut &'b mut [T]) -> &'a mut &'b mut [MaybeUninit<T>] { let s: *mut &mut [T] = s; let s = s as *mut &mut [MaybeUninit<T>]; &mut *s }
fn main() {
    let mut hs = [H { name: "", n: 0 }; 3]; let mut s = &mut hs[..];
    { let u = unsafe { de(&mut s) }; let mut it = u.iter_mut(); let x = it.next().unwrap(); *x = MaybeUninit::new(H { name: "a", n: 1 }); u[1] = MaybeUninit::new(H { name: "b", n: 2 }); if let Some(x) = u.last_mut() { *x = MaybeUninit::new(H { name: "c", n: 3 }); } }
    println!("{:?}", s); println!("{:?}", hs);
    let mut g = G { s: String::from("old") }; let p = &mut g as *mut G as *mut MaybeUninit<G>; unsafe { std::ptr::drop_in_place(p as *mut G); *p = MaybeUninit::new(G { s: "new".into() }); } println!("{:?}", g);
    let mut k = 5u32; { let q = unsafe { &mut *(&mut k as *mut u32 as *mut MaybeUninit<u32>) }; *q = MaybeUninit::new(9); } println!("{}", k);
    more();
    let mut a = MaybeUninit::new(1u16); let mut b = MaybeUninit::new(2u16); std::mem::swap(&mut a, &mut b); println!("{} {}", unsafe { a.assume_init() }, unsafe { b.assume_init() });
}
// The old value stays whole while the new one moves in.
#[allow(dead_code)] fn more() {
    let mut a = MaybeUninit::new(String::from("x")); let mut b = MaybeUninit::new(String::from("yy")); std::mem::swap(&mut a, &mut b);
    let o = std::mem::replace(&mut a, MaybeUninit::uninit()); println!("{} {}", unsafe { o.assume_init() }, unsafe { b.assume_init() });
    let mut v: [MaybeUninit<H>; 2] = [MaybeUninit::new(H { name: "p", n: 1 }), MaybeUninit::new(H { name: "q", n: 2 })]; v.swap(0, 1); let c = v[0]; v[0] = v[1]; v[1].write(H { name: "r", n: 3 }); println!("{:?} {:?} {:?}", unsafe { c.assume_init() }, unsafe { v[0].assume_init() }, unsafe { v[1].assume_init() });
    union U { a: u32, b: [u8; 4] } let mut x = U { a: 1 }; let mut y = U { b: [2, 0, 0, 0] }; std::mem::swap(&mut x, &mut y); println!("{} {:?}", unsafe { x.a }, unsafe { y.b });
    let mut w = 7u32; { let u = unsafe { &mut *(&mut w as *mut u32 as *mut U) }; *u = U { b: [1, 1, 0, 0] }; } println!("{}", w);
}
