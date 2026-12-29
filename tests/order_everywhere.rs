use std::panic::{catch_unwind as cu, AssertUnwindSafe as A};
fn p<T: std::fmt::Debug>(s: &str, t: T) -> T {
    print!("{s}={t:?} ");
    t
}
macro_rules! line {
    () => {
        println!()
    };
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct V {
    x: i32,
    y: i32,
}
struct G {
    v: Vec<Vec<i32>>,
    f: fn(i32) -> i32,
    n: i32,
}
impl G {
    fn at(&mut self, i: usize) -> &mut i32 {
        print!("at{i} ");
        &mut self.v[i][0]
    }
    fn me(&mut self) -> &mut G {
        print!("me ");
        self
    }
    fn by(&self, a: i32, b: i32) -> i32 {
        a * 10 + b + self.n
    }
    fn take(self, a: i32) -> i32 {
        self.n + a
    }
}
fn dbl(x: i32) -> i32 {
    print!("dbl ");
    x * 2
}
fn getf(n: i32) -> fn(i32) -> i32 {
    print!("getf{n} ");
    dbl
}
fn main() {
    std::panic::set_hook(Box::new(|i| {
        print!("[{}] ", i.payload().downcast_ref::<String>().cloned().unwrap_or(i.payload().downcast_ref::<&str>().unwrap_or(&"?").to_string()))
    }));
    let mut g = G { v: vec![vec![1, 2], vec![3, 4]], f: dbl, n: 1 };
    *g.at(p("i", 1)) = p("v", 5);
    line!();
    *g.at(1) += p("v", 5);
    line!();
    g.v[p("a", 0)][p("b", 1)] = p("c", 9);
    line!();
    g.v[p("a", 0)][p("b", 1)] -= p("c", 9);
    line!();
    println!("{:?}", g.v);
    g.me().v[p("a", 1)][0] = p("r", 1);
    line!();
    g.me().n += p("r", 1);
    line!();
    getf(p("n", 1))(p("arg", 2));
    line!();
    (g.f)(p("z", 1));
    line!();
    println!("{}", g.me().by(p("a", 1), p("b", 2)));
    let _ = V { y: p("y", 1), x: p("x", 2) };
    let _ = p("lo", 1)..p("hi", 3);
    let _ = [p("e", 7); 3];
    line!();
    let _ = cu(A(|| {
        let mut v = vec![1];
        v[p("oob", 5)] = p("rhs", 1);
    }));
    line!();
    let _ = cu(A(|| {
        let mut v = vec![1];
        v[p("oob", 5)] += p("rhs", 1);
    }));
    line!();
    let _ = cu(A(|| {
        let v = vec![1, 2];
        let _ = v[p("l", 9)] + p("r", 1);
    }));
    line!();
    let _ = cu(A(|| {
        let z = p("z", 0);
        let _ = p("num", 1) / z + p("never", 1);
    }));
    line!();
    let _ = cu(A(|| {
        let mut x = 250u8;
        x += p("a", 3) + p("b", 3);
        x += 1;
    }));
    line!();
    let _ = cu(A(|| {
        let o: Option<i32> = None;
        let _ = o.unwrap() + p("never", 1);
    }));
    line!();
    let _ = cu(A(|| {
        let mut a = [1, 2];
        a[p("i", 1)] /= p("zero", 0);
    }));
    line!();
    if p("a", false) && p("b", true) || p("c", true) && !p("d", false) {
        line!();
    }
    let t = p("t1", 1) < p("t2", 2) && p("t3", 3) == p("t4", 3);
    println!("{t}");
    let x = p("x", 5);
    let y = match x {
        n if p("g1", n > 9) => 1,
        n if p("g2", n > 4) => 2,
        _ => 3,
    };
    println!("{y}");
    println!("{} {b} {a} {:>w$}", p("f1", 1), p("f2", 2), w = p("w", 5), a = p("na", 3), b = p("nb", 4));
    assert_eq!(p("l", 1), p("r", 1), "msg {}", p("no", 1));
    assert!(p("t", true), "{}", p("no", 2));
    line!();
    let _ = cu(|| assert_eq!(p("l", 1), p("r", 2), "msg {}", p("yes", 1)));
    line!();
    debug_assert!(p("dbg", 1) == 1);
    line!();
    let mut v = vec![3, 1, 2];
    v.push(p("len", v.len() as i32));
    let l = v.len();
    v.swap(p("s1", 0), p("s2", l - 1));
    v.insert(p("at", 1), p("what", 8));
    line!();
    println!("{v:?}");
    let r = v.iter().map(|x| p("m", x + 1)).filter(|x| p("f", *x) % 2 == 0).take(2).collect::<Vec<_>>();
    println!("{r:?}");
    let mut st = vec![1];
    while let Some(x) = p("pop", st.pop()) {
        if x < 3 {
            st.push(x + 1);
        }
    }
    line!();
    let s = p("s", String::from("a")) + &p("t", String::from("b")) + p("u", "c");
    println!("{s}");
    println!("{}", G { v: vec![], f: dbl, n: p("n", 1) }.take(p("a", 2)));
    let mut a = [0; 3];
    let mut i = 0;
    a[{
        i += 1;
        i
    }] = {
        i += 1;
        i as i32
    };
    println!("{a:?} {i}");
    let (q, w) = (p("q", 1), p("w", 2));
    let z = {
        let q = q + p("in", 1);
        q
    } * w;
    println!("{z}");
    let c = |a: i32, b: i32| a - b;
    println!("{}", c(p("c1", 1), p("c2", 2)));
    let _u = -p("neg", 3) + !p("not", 0);
    line!();
    let k = p("cast", 300) as u8 as char;
    println!("{k}");
    let mut m = std::collections::BTreeMap::new();
    m.insert(p("k", 1), p("v", 2));
    *m.entry(p("e", 1)).or_insert(p("d", 0)) += p("x", 3);
    println!("{m:?} {}", m[&p("ix", 1)]);
    let b = Box::new((p("b0", 0), p("b1", 1)));
    println!("{}", b.0 + b.1);
    return p("ret", ());
}
