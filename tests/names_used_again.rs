mod consts {
    pub const PI: f64 = 3.0;
    pub const OS: &str = "mine";
    pub const MAX: u8 = 5;
    pub const E: i32 = 1;
    pub mod inner {
        pub const TAU: f64 = 6.0;
    }
}
mod f64x {
    pub const MAX: i32 = 1;
}
use consts::inner as i;
struct MAX;
impl MAX {
    const MIN: i32 = 7;
    const BITS: u32 = 1;
}
#[derive(Debug)]
struct S {
    n: i32,
}
struct Grid;
impl Grid {
    const W: usize = 3;
    const H: usize = Self::W * 2;
    fn a() -> [u8; Self::H] {
        [0; Self::H]
    }
}
trait K {
    const N: i32 = 5;
    const M: i32 = Self::N + 1;
}
impl K for Grid {}
impl K for S {
    const N: i32 = 8;
}
fn shadow() -> i32 {
    let mut x = 1;
    let r = &mut x;
    let x = "other";
    *r += 4;
    let q = *r;
    println!("{x} {q}");
    let mut v = 5;
    let p = &mut v;
    *p += 1;
    let y = *p;
    let v = v + y;
    let w = &v;
    let v = 100;
    println!("{w} {v}");
    *w
}
fn main() {
    println!("{} {} {} {} {}", consts::PI, consts::OS, consts::MAX, consts::E, i::TAU);
    println!("{} {} {}", f64x::MAX, MAX::MIN, MAX::BITS);
    println!("{} {}", std::f64::consts::PI, f64::MAX);
    println!("{} {} {} {} {}", Grid::a().len(), Grid::N, Grid::M, S::N, S::M);
    shadow();
    let x = 1;
    let f = || x;
    let x = 2;
    println!("{} {x}", f());
    let mut c = 0;
    let mut inc = || {
        c += 1;
        c
    };
    inc();
    let k = inc();
    let c2 = c;
    let c = "s";
    println!("{k} {c2} {c}");
    {
        let x = 3;
        let g = move || x;
        {
            let x = 4;
            println!("{} {x}", g());
        }
    }
    let mut n = 1;
    let mut mv = move || {
        n += 1;
        n
    };
    println!("{} {} {n}", mv(), mv());
    n = 50;
    println!("{} {n}", mv());
    let mut s = S { n: 1 };
    {
        let mut h = || s.n += 1;
        h();
        h();
    }
    println!("{s:?}");
    let mut t = move || {
        s.n += 1;
        s.n
    };
    println!("{} {}", t(), t());
    let mut arr = [1, 2];
    let mut a = move || {
        arr[0] += 1;
        arr[0]
    };
    println!("{} {} {arr:?}", a(), a());
    arr[1] = 7;
    println!("{} {arr:?}", a());
    let mut tot = 0;
    [1, 2, 3].iter().for_each(|x| {
        let x = x * 2;
        tot += x
    });
    println!("{tot}");
    let add = |a: i32| move |b: i32| a + b;
    let a5 = add(5);
    let a6 = add(6);
    println!("{} {}", a5(1), a6(1));
    fn mk(mut n: i32) -> impl FnMut() -> i32 {
        move || {
            n *= 2;
            n
        }
    }
    let (mut p, mut q) = (mk(1), mk(10));
    println!("{} {} {}", p(), q(), p());
    let mut fs: Vec<Box<dyn FnMut() -> i32>> = Vec::new();
    let mut i = 0;
    while i < 2 {
        let mut z = i * 10;
        fs.push(Box::new(move || {
            z += i;
            z
        }));
        i += 1;
    }
    i = 100;
    println!("{} {} {} {i}", fs[0](), fs[1](), fs[1]());
    let mut cl = mv;
    let mut cl2 = cl;
    println!("{} {}", cl(), cl2());
    let r = {
        let y = 5;
        let f = |z| y + z;
        f(1) + {
            let y = 6;
            y
        }
    };
    println!("{r}");
    fn rec(n: u32, f: &mut dyn FnMut(u32)) {
        if n > 0 {
            f(n);
            rec(n - 1, f);
            f(n)
        }
    }
    let mut o = vec![];
    rec(3, &mut |n| o.push(n));
    println!("{o:?}");
    let early = |n: i32| -> Result<i32, String> {
        if n > 2 {
            return Err("big".into());
        }
        let m: i32 = "4".parse().map_err(|_| "p".to_string())?;
        Ok(n + m)
    };
    println!("{:?} {:?}", early(1), early(3));
    let v: Vec<i32> = (0..5)
        .map(|i| {
            if i % 2 == 0 {
                return i;
            }
            -i
        })
        .collect();
    println!("{v:?}");
    let mut st = String::new();
    let mut push = |c: char| {
        st.push(c);
        st.len()
    };
    push('a');
    let l = push('é');
    println!("{l} {st}");
    let cnt = std::cell::Cell::new(0);
    let b = || cnt.set(cnt.get() + 1);
    b();
    b();
    println!("{}", cnt.get());
    let mut opt = Some(3);
    let mut tk = || opt.take();
    println!("{:?} {:?}", tk(), tk());
    println!("{opt:?}");
}
