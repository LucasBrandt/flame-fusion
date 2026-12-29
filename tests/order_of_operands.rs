// order of evaluation
fn t(n: i32) -> i32 {
    println!("t{n}");
    n
}
fn tu(n: usize) -> usize {
    println!("tu{n}");
    n
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct P {
    a: i32,
    b: i32,
}
struct S {
    v: Vec<i32>,
    p: P,
}
impl S {
    fn m(&mut self) -> &mut Self {
        println!("m");
        self
    }
    fn add(&mut self, x: i32, y: i32) -> i32 {
        self.p.a += x;
        self.p.b += y;
        self.p.a
    }
}
fn vecm<'a>(v: &'a mut Vec<i32>, s: &str) -> &'a mut Vec<i32> {
    println!("vec {s}");
    v
}
fn main() {
    let mut v = vec![1, 2, 3, 4];
    vecm(&mut v, "l")[tu(1)] = t(5);
    println!("{v:?}");
    vecm(&mut v, "l")[tu(1)] += t(5);
    println!("{v:?}");
    let mut x = 1;
    x += {
        x = 10;
        5
    };
    println!("{x}");
    let y = x + {
        x = 100;
        x
    };
    println!("{y} {x}");
    let y = {
        x += 1;
        x
    } + x * {
        x = 3;
        x
    };
    println!("{y}");
    let arr = [
        x,
        {
            x += 1;
            x
        },
        x,
        {
            x *= 2;
            x
        },
    ];
    println!("{arr:?}");
    let tup = (
        x,
        {
            x = 9;
            x
        },
        x,
    );
    println!("{tup:?}");
    let p = P { b: t(1), a: t(2) };
    println!("{p:?}");
    let q = P {
        a: {
            x += 1;
            x
        },
        ..{
            x += 1;
            P { a: x, b: x }
        }
    };
    println!("{q:?} {x}");
    let mut s = S { v: vec![1, 2, 3], p };
    let r = s.m().add(t(7), t(8)) + s.m().add(1, 1) * s.p.b;
    println!("{r}");
    let i = 0usize;
    let mut i2 = i;
    s.v[i2] = {
        i2 += 1;
        i2 as i32 * 10
    };
    println!("{:?} {i2}", s.v);
    s.v[{
        i2 += 1;
        i2
    }] = {
        i2 = 0;
        77
    };
    println!("{:?} {i2}", s.v);
    let mut i3 = 0;
    s.v[i3] += {
        i3 = 2;
        1000
    };
    println!("{:?} {i3}", s.v);
    let mut a = [P { a: 1, b: 2 }; 3];
    a[1].a = 5;
    let b = a;
    a[1].b = 6;
    a[0] = a[1];
    a[0].a = 99;
    println!("{a:?} {b:?}");
    let f = |x: P, y: P| x.a + y.b;
    println!(
        "{}",
        f(a[0], {
            a[0].a = 1;
            a[0].b = 1;
            a[0]
        })
    );
    let c = (a[2], {
        a[2].a = 1234;
        a[2]
    });
    println!("{c:?}");
    fn two(x: P, y: i32) -> i32 {
        x.a + y
    }
    println!(
        "{}",
        two(a[2], {
            a[2].a = 0;
            1
        })
    );
    let d = [a[2], {
        a[2].a = 4321;
        a[2]
    }];
    println!("{d:?}");
    println!(
        "{}",
        x < {
            x = 1000;
            x
        }
    );
    println!(
        "{}",
        x == {
            x = 1001;
            x
        }
    );
    let z =
        x - {
            let k = x;
            x = 5;
            k / 2
        } - x;
    println!("{z}");
    let w = -x + {
        x = 7;
        x
    };
    println!("{w}");
    let mut n = 3u8;
    let r = (n as i32) + {
        n = 200;
        n as i32
    };
    println!("{r}");
    let sum = n.wrapping_add({
        n = 100;
        n
    });
    println!("{sum}");
    let t2 = (a[1], a[1].a, {
        a[1] = P { a: 0, b: 0 };
        3
    });
    println!("{t2:?}");
}
