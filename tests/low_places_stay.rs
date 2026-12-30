// What is swapped or replaced changes, and stays where it is.
use std::cell::Cell;
use std::mem::{replace, swap, take};
#[derive(Debug, Default, Clone)]
struct S {
    a: i32,
    v: Vec<i32>,
    n: N,
}
#[derive(Debug, Default, Clone, PartialEq)]
struct N {
    x: u8,
    y: u16,
}
fn at<T>(x: &T) -> usize {
    x as *const T as usize
}
fn main() {
    let mut s = S {
        a: 1,
        v: vec![1, 2],
        n: N { x: 1, y: 2 },
    };
    let mut t = S {
        a: 2,
        v: vec![3],
        n: N { x: 3, y: 4 },
    };
    let (ps, pt) = (at(&s), at(&t));
    let (pn, pm) = (at(&s.n), at(&t.n));
    let (va, vb) = (s.v.as_ptr(), t.v.as_ptr());
    swap(&mut s, &mut t);
    println!(
        "{} {} {} {} {} {}",
        ps == at(&s),
        pt == at(&t),
        pn == at(&s.n),
        pm == at(&t.n),
        va == t.v.as_ptr(),
        vb == s.v.as_ptr()
    );
    let old = replace(
        &mut s,
        S {
            a: 9,
            v: vec![9],
            n: N::default(),
        },
    );
    println!(
        "{} {} {} {} {:?} {:?}",
        ps == at(&s),
        pn == at(&s.n),
        at(&old) != ps,
        old.v.as_ptr() == vb,
        old,
        s
    );
    swap(&mut s.n, &mut t.n);
    println!("{} {} {:?} {:?}", pn == at(&s.n), pm == at(&t.n), s, t);
    let q = &mut t as *mut S;
    unsafe {
        (*q).a = 77;
        let o = replace(&mut *q, S::default());
        println!("{:?} {:?}", o, *q);
        std::ptr::swap(q, &mut s);
    }
    println!("{:?} {:?} {}", s, t, pt == at(&t));
    let mut c = Cell::new(5);
    let mut d = Cell::new(6);
    let (pc, pd) = (at(&c), at(&d));
    swap(&mut c, &mut d);
    println!("{} {} {:?} {:?}", pc == at(&c), pd == at(&d), c, d);
    let e = replace(&mut c, Cell::new(7));
    println!("{} {:?} {:?}", pc == at(&c), e, c);
    let rc = c.as_ptr();
    unsafe { *rc = 8 };
    println!("{:?} {}", c, rc as usize == pc);
    t = S { a: 1, ..t };
    let mut arr = [N::default(), N { x: 1, y: 1 }];
    let (p0, p1) = (at(&arr[0]), at(&arr[1]));
    arr.swap(0, 1);
    println!("{} {} {:?}", p0 == at(&arr[0]), p1 == at(&arr[1]), arr);
    let k = take(&mut arr[0]);
    println!("{} {:?} {:?}", p0 == at(&arr[0]), k, arr);
    let mut v = vec![N::default(), N { x: 1, y: 1 }, N { x: 2, y: 2 }];
    let (p0, p2) = (at(&v[0]), at(&v[2]));
    v.reverse();
    println!("{} {} {}", p0 == at(&v[0]), p2 == at(&v[2]), p2 - p0);
    v.remove(0);
    println!("{} {:?}", p0 == at(&v[0]), v);
    v.insert(0, N { x: 5, y: 5 });
    println!("{} {} {:?}", p0 == at(&v[0]), p2 == at(&v[2]), v);
    v.sort_by_key(|n| n.x);
    println!("{} {:?}", p0 == at(&v[0]), unsafe { &*(p0 as *const N) });
}
