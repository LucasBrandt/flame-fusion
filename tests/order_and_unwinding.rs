use std::panic::catch_unwind;
struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0)
    }
}
struct Q(i32);
impl PartialEq for Q {
    fn eq(&self, o: &Q) -> bool {
        if o.0 == 9 {
            panic!("eq")
        }
        self.0 == o.0
    }
}
#[derive(Clone, Debug)]
struct Tree {
    kids: Vec<Tree>,
    v: i32,
}
fn two(d: D, b: bool) {
    println!("{} {b}", d.0);
}
struct De(Q);
impl std::ops::Deref for De {
    type Target = Q;
    fn deref(&self) -> &Q {
        panic!("deref")
    }
}
struct Two {
    a: D,
    b: bool,
}
fn mk(s: &'static str) -> D {
    println!("mk {s}");
    D(s)
}
fn early(n: i32) -> Option<i32> {
    two(mk("e1"), {
        if n > 0 {
            return None;
        }
        true
    });
    let t = (mk("e2"), Some(n).filter(|x| *x == 0)?);
    println!("{}", t.0 .0);
    Some(1)
}
fn main() {
    let r = catch_unwind(|| two(D("a"), Q(1) == Q(9)));
    println!("{}", r.is_err());
    let r = catch_unwind(|| {
        let d = De(Q(1));
        two(D("b"), (*d).0 == 1)
    });
    println!("{}", r.is_err());
    let r = catch_unwind(|| {
        let c = std::cell::RefCell::new(1);
        let _g = c.borrow_mut();
        let k = 1;
        two(D("c"), {
            let z = *c.borrow();
            z == k
        })
    });
    println!("{}", r.is_err());
    let r = catch_unwind(|| {
        let v = vec![1];
        let _t = Two { a: mk("s"), b: v[3] == 1 };
    });
    println!("{}", r.is_err());
    let r = catch_unwind(|| {
        let v: Vec<i32> = vec![1];
        let _t = Two { b: v.is_empty(), ..Two { a: mk("fru"), b: v[4] == 1 } };
    });
    println!("{}", r.is_err());
    println!("{:?} {:?} {:?}", early(1), early(0), early(-1));
    let r = catch_unwind(|| {
        let _v = vec![mk("v1"), mk("v2"), {
            if true {
                panic!("mid")
            }
            mk("v3")
        }];
    });
    println!("{}", r.is_err());
    let r = catch_unwind(|| {
        let mut t = Two { a: mk("old"), b: true };
        t.a = {
            if t.b {
                panic!("asg")
            }
            mk("new")
        };
    });
    println!("{}", r.is_err());
    for i in 0..3 {
        let _x = (mk("l"), if i == 1 { continue } else { i });
        println!("it {i}");
    }
    let r = loop {
        let _y = [mk("m"), break 5];
    };
    println!("{r}");
    let base = Two { a: mk("base"), b: false };
    let n = Two { b: true, ..base };
    println!("{} {}", n.a.0, base.b);
    let n2 = Two { a: mk("n2"), ..n };
    println!("{} {}", n2.a.0, n2.b);
    let z = Two { a: mk("z1"), ..Two { a: mk("z2"), b: true } };
    println!("z {}", z.a.0);
}
