#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
#[derive(Debug)] struct S { a: i32, d: D, e: D }
fn g<F: FnMut(i32)>(mut f: F) { f(1); println!("g") }
fn main() {
    let v = (1, D(2)); { let (a, b) = v; println!("{a} {b:?} {}", v.0); } println!("{}", v.0);
    let s = S { a: 1, d: D(3), e: D(4) }; { let S { a, d, .. } = s; println!("{a} {d:?} {:?} {}", s.e, s.a); } println!("{}", s.a);
    let v = (1, D(5)); { let f = || { let (a, b) = v; println!("{a} {b:?} {}", v.0); }; f(); println!("{}", v.0); } println!("{}", v.0);
    let s = S { a: 1, d: D(6), e: D(7) }; { let f = || { let S { a, d, .. } = s; println!("{a} {d:?} {:?} {}", s.e, s.a); }; f(); } println!("{}", s.a);
    let o = D(8); let r = &o; drop(r); println!("kept"); let mut r = &o; drop(r); println!("kept");
    let q = D(9); let mut f = move |x| println!("{x} {q:?}"); g(&mut f); g(&f); println!("still"); f(2);
}
