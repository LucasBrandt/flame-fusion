use std::cell::Cell;
use std::cmp::Reverse;
use std::num::{Saturating, Wrapping};
use std::ops::{Bound, ControlFlow};
use std::task::Poll;
#[derive(Debug, Clone, Copy, PartialEq)]
struct V {
    x: i32,
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct G<T> {
    t: T,
    u: Option<T>,
}
#[derive(Debug, Clone, Copy)]
struct Tup(V, Wrapping<u8>, Reverse<V>);
#[derive(Debug, Clone, Copy)]
struct U;
#[derive(Debug, Clone, Copy)]
enum N {
    A(Option<V>),
    B([V; 2]),
}
#[derive(Debug)]
struct Hold {
    n: N,
    g: G<V>,
    r: Result<V, i32>,
}
fn gen<T: Copy>(a: &mut [T], i: usize, j: usize) {
    let t = a[i];
    a[i] = a[j];
    a[j] = t;
}
fn main() {
    let mut w = Wrapping(250u8);
    let w2 = w;
    w.0 = 3;
    w += 254;
    println!("{w} {w2}");
    w -= Wrapping(5);
    println!("{w} {:?}", w << 3);
    let mut s = Saturating(250u8);
    let s2 = s;
    s += 10;
    println!("{s} {s2}");
    s.0 = 1;
    println!("{s} {s2}");
    let mut r = Reverse(V { x: 1 });
    let r2 = r;
    r.0.x = 2;
    println!("{r:?} {r2:?}");
    r.0 = V { x: 9 };
    let r3 = r;
    r.0.x += 1;
    println!("{r:?} {r3:?}");
    let mut p = Poll::Ready(V { x: 1 });
    let p2 = p;
    if let Poll::Ready(v) = &mut p {
        v.x = 5;
    }
    println!("{p:?} {p2:?}");
    let mut b = Bound::Included(V { x: 1 });
    let b2 = b;
    if let Bound::Included(v) = &mut b {
        v.x = 5;
    }
    println!("{b:?} {b2:?}");
    let mut c: ControlFlow<V, i32> = ControlFlow::Break(V { x: 1 });
    let c2 = c;
    if let ControlFlow::Break(v) = &mut c {
        v.x = 5;
    }
    println!("{c:?} {c2:?}");
    let mut g = G { t: V { x: 1 }, u: Some(V { x: 2 }) };
    let g2 = g;
    g.t.x = 10;
    g.u.as_mut().unwrap().x = 20;
    println!("{g:?} {g2:?}");
    let mut gi = G { t: 1, u: Some(2) };
    let gi2 = gi;
    *gi.u.as_mut().unwrap() = 20;
    gi.t += 1;
    println!("{gi:?} {gi2:?}");
    let mut t = Tup(V { x: 1 }, Wrapping(1), Reverse(V { x: 1 }));
    let t2 = t;
    t.0.x = 2;
    t.1 .0 = 2;
    t.2 .0.x = 2;
    println!("{t:?} {t2:?}");
    let mut n = N::A(Some(V { x: 1 }));
    let n2 = n;
    if let N::A(Some(v)) = &mut n {
        v.x = 2;
    }
    println!("{n:?} {n2:?}");
    if let N::A(o) = &mut n {
        *o = None;
    }
    println!("{n:?} {n2:?}");
    let mut n = N::B([V { x: 1 }; 2]);
    let n2 = n;
    match n {
        N::B(ref mut a) => a[0].x = 3,
        _ => {}
    }
    println!("{n:?} {n2:?}");
    if let N::B([_, z]) = &mut n {
        z.x = 8
    }
    println!("{n:?} {n2:?}");
    let mut h = Hold { n, g, r: Ok(V { x: 1 }) };
    let hn = h.n;
    let hg = h.g;
    let hr = h.r;
    if let N::B(a) = &mut h.n {
        a[1].x = 99;
    }
    h.g.t.x = 98;
    if let Ok(v) = h.r.as_mut() {
        v.x = 97
    }
    println!("{h:?} {hn:?} {hg:?} {hr:?}");
    let mut a = [V { x: 1 }, V { x: 2 }, V { x: 3 }];
    gen(&mut a, 0, 2);
    a[0].x = 30;
    println!("{a:?}");
    let m = *a.iter().max_by_key(|v| v.x).unwrap();
    a[0].x = 0;
    println!("{m:?}");
    let first = a[0];
    let [mut q, .., z] = a;
    q.x = 5;
    println!("{a:?} {first:?} {z:?} {q:?}");
    let mut o = Some(a);
    let o2 = o;
    o.as_mut().unwrap()[0].x = 7;
    println!("{o:?} {o2:?}");
    let mut e = o.unwrap();
    e[1].x = 70;
    println!("{o:?}");
    let mut e = o.unwrap_or_default2();
    e[0].x = 1;
    println!("{o:?}");
    let v = V { x: 1 };
    let cl = |mut v: V| {
        v.x += 1;
        v
    };
    println!("{:?} {v:?}", cl(v));
    let f: fn(V) -> V = |mut v| {
        v.x += 1;
        v
    };
    println!("{:?} {v:?}", f(v));
    let l: Vec<V> = a.iter().map(|v| *v).collect();
    a[1].x = -1;
    println!("{l:?}");
    let l2: Vec<V> = a.iter().map(|&v| v).collect();
    a[1].x = -2;
    println!("{l2:?}");
    let mut l3 = a.to_vec();
    l3[0].x = 1000;
    println!("{a:?}");
    let c = Cell::new(a);
    let mut d = c.get();
    d[0].x = 44;
    println!("{:?}", c.get());
    let cs = Cell::new(Some(v));
    if let Some(mut v) = cs.get() {
        v.x = 3;
    }
    println!("{:?}", cs.get());
    let (mut x, y) = {
        let v = V { x: 4 };
        (v, v)
    };
    x.x = 5;
    println!("{x:?} {y:?}");
    let s = [v, v];
    let mut s = s;
    s[0].x = 6;
    println!("{s:?} {v:?}");
    let mut b = Box::new(v);
    b.x = 7;
    let ub = *b;
    b.x = 8;
    println!("{v:?} {b:?} {ub:?}");
    let r = &a;
    let mut k = r[0];
    k.x = 1;
    let mut arr = *r;
    arr[0].x = 55;
    println!("{a:?} {k:?} {arr:?}");
    let rr = &r;
    let mut z = **rr;
    z[1].x = 12;
    println!("{a:?}");
    let U = U;
    let mut it = a.iter().copied().peekable();
    let mut pk = *it.peek().unwrap();
    pk.x = 777;
    println!("{:?} {:?}", it.next(), a);
    let z = a.iter().fold(V { x: 0 }, |mut acc, v| {
        acc.x += v.x;
        acc
    });
    println!("{z:?}");
    let mut last = a[0];
    for v in &a {
        if v.x > last.x {
            last = *v;
        }
        last.x += 1;
    }
    println!("{a:?} {last:?}");
}
trait X {
    fn unwrap_or_default2(self) -> [V; 3];
}
impl X for Option<[V; 3]> {
    fn unwrap_or_default2(self) -> [V; 3] {
        self.unwrap()
    }
}
