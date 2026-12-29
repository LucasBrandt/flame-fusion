use std::cell::{Cell, RefCell};
use std::ops::{Add, AddAssign, Index, IndexMut};
use std::rc::Rc;
struct S {
    n: i32,
    i: usize,
    v: Vec<i32>,
    t: (i32, i32),
    a: [i32; 4],
}
fn step(s: &mut S) -> i32 {
    s.n += 100;
    s.i += 1;
    s.t.0 += 1000;
    1
}
struct O;
impl O {
    fn f(&self, s: &mut S) -> i32 {
        step(s)
    }
}
fn ix(n: usize) -> usize {
    println!("ix{n}");
    n
}
fn val(n: i32) -> i32 {
    println!("val{n}");
    n
}
fn gen<T: AddAssign + Copy>(v: &mut [T], x: T, f: &dyn Fn(&str)) {
    v[{
        f("left");
        0
    }] += {
        f("right");
        x
    };
}
fn gen2<T: AddAssign<T> + Copy + Add<Output = T>>(mut a: T, b: T) -> T {
    a += b;
    a
}
static mut COUNT: i32 = 5;
fn bump() -> i32 {
    unsafe {
        COUNT += 10;
        1
    }
}
#[derive(Clone, Copy, Debug)]
struct M(i32);
impl AddAssign<i32> for M {
    fn add_assign(&mut self, o: i32) {
        println!("aa {} {}", self.0, o);
        self.0 += o;
    }
}
struct Ix(Vec<M>);
impl Index<usize> for Ix {
    type Output = M;
    fn index(&self, i: usize) -> &M {
        println!("index {i}");
        &self.0[i]
    }
}
impl IndexMut<usize> for Ix {
    fn index_mut(&mut self, i: usize) -> &mut M {
        println!("index_mut {i}");
        &mut self.0[i]
    }
}
fn main() {
    updates();
    let mut s = S { n: 1, i: 0, v: vec![1, 2, 3, 4, 5, 6, 7, 8, 9], t: (1, 2), a: [1, 2, 3, 4] };
    s.n += step(&mut s);
    println!("{}", s.n);
    {
        let r = &mut s;
        r.n += step(r);
        println!("{}", r.n);
        r.t.0 += step(r);
        println!("{:?}", r.t);
        r.n -= O.f(r);
        println!("{}", r.n);
        r.v[r.i] = step(r);
        println!("{:?} {}", r.v, r.i);
        r.v[r.i] += step(r);
        println!("{:?} {}", r.v, r.i);
    }
    s.i = 0;
    {
        let r = &mut s;
        r.a[r.i] = step(r) * 7;
        r.a[r.i] -= step(r);
        println!("{:?}", r.a);
        r.n = r.n + step(r);
        println!("{}", r.n);
        r.n = step(r) + r.n;
        println!("{}", r.n);
    }
    let mut x = 1;
    let mut inc = || {
        x += 1;
        x
    };
    x += inc();
    println!("{x}");
    let mut k = 0usize;
    let mut arr = [0; 5];
    let mut nx = || {
        k += 1;
        k as i32
    };
    arr[k] = nx();
    println!("{arr:?}");
    let mut v = vec![1, 2, 3];
    v[ix(0)] += val(1);
    v[ix(1)] += &val(2);
    println!("{v:?}");
    gen(&mut v, 5, &|s| println!("{s}"));
    println!("{v:?}");
    println!("{}", gen2(1, 2));
    unsafe {
        COUNT += bump();
        let c = COUNT;
        println!("{c}");
        COUNT = COUNT + bump();
        let c = COUNT;
        println!("{c}");
        COUNT *= {
            COUNT = 3;
            2
        };
        let c = COUNT;
        println!("{c}");
    }
    let mut m = Ix(vec![M(1), M(2)]);
    m[ix(1)] += val(3);
    m[ix(0)] = M(val(9));
    println!("{:?}", m.0);
    let mut mm = [M(1); 2];
    mm[ix(1)] += val(4);
    println!("{mm:?}");
    let c = Cell::new(1);
    c.set(
        c.get() + {
            c.set(10);
            1
        },
    );
    println!("{}", c.get());
    let rc = RefCell::new(5);
    *rc.borrow_mut() += {
        let v = *rc.borrow();
        v * 2
    };
    println!("{rc:?}");
    let r2 = Rc::new(RefCell::new(vec![1, 2]));
    let q = r2.borrow().len();
    let first = r2.borrow()[0];
    r2.borrow_mut()[q - 1] += first + 5;
    println!("{r2:?}");
    let mut st = String::from("a");
    st += {
        println!("rhs");
        "b"
    };
    let mut ss = vec![String::new(), String::new()];
    ss[ix(1)] += {
        val(5);
        "x"
    };
    println!("{st} {ss:?}");
    let mut b = true;
    b &= {
        b = false;
        true
    };
    println!("{b}");
    let mut f = 1.0f64;
    f += {
        f = 5.0;
        f
    };
    println!("{f}");
    let mut z = 5u8;
    z <<= {
        z = 1;
        2
    };
    println!("{z}");
    z -= {
        z = 10;
        3u8
    };
    println!("{z}");
    let mut o = Some(1);
    *o.as_mut().unwrap() += val(6);
    println!("{o:?}");
    let mut mp = std::collections::HashMap::new();
    *mp.entry({
        val(1);
        1
    })
    .or_insert(0) += val(2);
    println!("{mp:?}");
    mp.insert(val(3), val(4));
    mp.insert(
        {
            let l = mp.len();
            l as i32 + 10
        },
        mp.len() as i32,
    );
    println!("{}", mp[&12]);
    let l = v.len();
    v.push(l as i32);
    v.push(v.len() as i32);
    println!("{v:?}");
    let n = v.len();
    v[n - 1] = v[0] + {
        v[0] = 50;
        v[0]
    };
    println!("{v:?}");
    let w = v.iter().map(|x| x + val(0)).take(1).chain([val(8)]).collect::<Vec<_>>();
    println!("{w:?}");
}

// The base of a struct update comes last, and may change what the fields before it have read.
#[derive(Debug, Clone, Copy)]
struct Update {
    a: i32,
    b: i32,
}

fn count(n: &mut i32) -> Update {
    *n += 5;
    Update { a: *n, b: *n }
}

fn updates() {
    let mut n = 1;
    println!("{:?} {n}", Update { a: n, ..count(&mut n) });
}
