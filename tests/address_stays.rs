#[derive(Clone, Debug, PartialEq)]
struct S { a: u32, b: [u16; 2] }
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
struct W { s: S, d: D, v: Vec<u8> }
fn at<T>(x: &T) -> usize { x as *const T as usize }
fn through() {
    let mut x = S { a: 1, b: [2, 3] };
    let p = &raw const x;
    let q = &raw const x.b[1];
    let r = &mut x; *r = S { a: 4, b: [5, 6] };
    println!("{} {}", p == &raw const x, q == &raw const x.b[1]);
    unsafe { println!("{:?} {}", *p, *q); }
    let mut w = W { s: x.clone(), d: D(1), v: vec![1] };
    let (a, b, c, d) = (at(&w), at(&w.s.b), at(&w.d), at(&w.v));
    let r = &mut w; *r = W { s: S { a: 9, b: [8, 7] }, d: D(2), v: vec![2, 3] };
    println!("{} {} {} {}", a == at(&w), b == at(&w.s.b), c == at(&w.d), d == at(&w.v));
    let mut t = (1u8, S { a: 1, b: [1, 1] });
    let k = at(&t.1);
    let r = &mut t; *r = (2, S { a: 2, b: [2, 2] });
    println!("{}", k == at(&t.1));
    let mut arr = [1u32, 2, 3];
    let r = &raw mut arr;
    let e = &mut arr; *e = [4, 5, 6];
    println!("{} {}", r == &raw mut arr, unsafe { (*r)[1] });
    let mut v = vec![S { a: 1, b: [2, 3] }]; let pv = &raw const v; let p0 = &raw const v[0];
    let e = &mut v; *e = vec![S { a: 2, b: [2, 3] }];
    println!("{} {} {}", pv == &raw const v, p0 == &raw const v[0], unsafe { (&(*pv))[0].a });
    let mut o = Some(S { a: 1, b: [2, 3] }); let po = &raw const o; let e = &mut o; *e = Some(S { a: 7, b: [2, 3] });
    println!("{} {:?}", po == &raw const o, unsafe { &*po });
    let mut m = std::collections::HashMap::from([(1, 2)]); let po = &raw const m; let e = &mut m; *e = Default::default();
    println!("{} {:?}", po == &raw const m, unsafe { &*po });
}
fn directly() {
    let mut x = S { a: 1, b: [2, 3] };
    let p = &raw const x;
    let q = &raw const x.b[1];
    x = S { a: 4, b: [5, 6] };
    println!("{} {}", p == &raw const x, q == &raw const x.b[1]);
    unsafe { println!("{:?} {}", *p, *q); }
    let mut w = W { s: x.clone(), d: D(1), v: vec![1] };
    let (a, b, c, d) = (at(&w), at(&w.s.b), at(&w.d), at(&w.v));
    w = W { s: S { a: 9, b: [8, 7] }, d: D(2), v: vec![2, 3] };
    println!("{} {} {} {}", a == at(&w), b == at(&w.s.b), c == at(&w.d), d == at(&w.v));
    let mut t = (1u8, S { a: 1, b: [1, 1] });
    let k = at(&t.1);
    t = (2, S { a: 2, b: [2, 2] });
    println!("{}", k == at(&t.1));
    let mut arr = [1u32, 2, 3];
    let r = &raw mut arr;
    arr = [4, 5, 6];
    println!("{} {}", r == &raw mut arr, unsafe { (*r)[1] });
    let mut v = vec![S { a: 1, b: [2, 3] }]; let pv = &raw const v; let p0 = &raw const v[0];
    v = vec![S { a: 2, b: [2, 3] }];
    println!("{} {} {}", pv == &raw const v, p0 == &raw const v[0], unsafe { (&(*pv))[0].a });
    let mut o = Some(S { a: 1, b: [2, 3] }); let po = &raw const o; o = Some(S { a: 7, b: [2, 3] });
    println!("{} {:?}", po == &raw const o, unsafe { &*po });
}
fn main() { through(); directly(); }
