struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
#[derive(Debug)]
struct S { a: u8 }
fn main() {
    let mut v = vec![1, 2, 3]; let hv = &raw const v; let old = v.as_ptr();
    let mut n = vec![4, 5]; let p = n.as_mut_ptr(); let q = &raw const n[1];
    v = n; v[0] = 9; unsafe { println!("{} {} {}", *p, *q, (*hv).len()); *p = 7; } println!("{:?}", v); println!("{} {}", p == v.as_mut_ptr(), old == v.as_ptr());
    let mut s = String::from("abc"); let hs = &raw const s; let n = String::from("xyz"); let p = n.as_ptr(); s = n; s.make_ascii_uppercase(); unsafe { println!("{} {} {s} {}", *p, p == s.as_ptr(), *hs); }
    let mut v = vec![1u8, 2, 3]; let r = &mut v; let n = vec![4u8, 5]; let p = n.as_ptr(); *r = n; r[1] = 8; unsafe { println!("{} {} {:?}", *p.add(1), p == v.as_ptr(), v); }
    let mut a = [1, 2, 3]; let p = a.as_ptr(); a = [4, 5, 6]; a[0] = 10; unsafe { println!("{} {}", *p, p == a.as_ptr()); }
    let mut b = Box::new([1, 2]); let p = &raw const *b; let n = Box::new([3, 4]); let q = &raw const *n; b = n; b[0] = 5; unsafe { println!("{:?} {} {}", *q, p == &raw const *b, q == &raw const *b); }
    let mut d = std::collections::VecDeque::from([1, 2]); let n = std::collections::VecDeque::from([3, 4]); let p = &raw const n[0]; d = n; d[0] = 8; unsafe { println!("{} {}", *p, p == &raw const d[0]); }
    let mut b = Box::new(S { a: 1 }); let h = &raw const b; let n = Box::new(S { a: 2 }); let q = &raw const *n; b = n; b.a = 6; unsafe { println!("{:?} {} {:?}", *q, q == &raw const *b, *h); }
    let mut v = vec![D(1), D(2)]; let h = &raw const v; let n = vec![D(3)]; let p = &raw const n[0]; v = n; v[0].0 = 4; unsafe { println!("| {} {} {}", (*p).0, (*h).len(), p == &raw const v[0]); }
    let mut a = [D(5), D(6)]; let p = &raw const a[1]; a = [D(7), D(8)]; unsafe { println!("| {} {}", (*p).0, p == &raw const a[1]); }
    let r = &mut v; let n = vec![D(9)]; let p = &raw const n[0]; *r = n; r[0].0 = 10; unsafe { println!("| {} {}", (*p).0, p == &raw const v[0]); }
    let mut x = vec![S { a: 1 }]; let e = &raw mut x[0]; x = vec![S { a: 2 }, S { a: 3 }]; println!("{} {}", e == &raw mut x[0], x.len()); x = Vec::with_capacity(9); println!("{:?} {}", x, x.capacity());
}
