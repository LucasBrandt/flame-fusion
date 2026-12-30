#[derive(Debug)]
struct I {
    v: i32,
}
#[derive(Debug)]
struct S {
    a: i32,
    i: I,
    t: (i32, I),
    r: [I; 2],
    z: Vec<i32>,
}
fn s(n: i32) -> S {
    S {
        a: n,
        i: I { v: n },
        t: (n, I { v: n }),
        r: [I { v: n }, I { v: n + 1 }],
        z: vec![n],
    }
}
fn main() {
    let mut x = s(1);
    let (p, q, r, w, z, a) = (
        &raw mut x,
        &raw const x.i,
        &raw const x.t.1,
        &raw const x.r[1],
        &raw const x.z,
        &raw const x.a,
    );
    x = s(5);
    unsafe {
        println!("{:?} {:?} {:?} {:?} {:?} {}", *p, *q, *r, *w, *z, *a);
    }
    println!(
        "{} {} {} {}",
        p == &raw mut x,
        q == &raw const x.i,
        r == &raw const x.t.1,
        w == &raw const x.r[1]
    );
}
