// exit: 4
#[derive(Debug, Clone, Copy, PartialEq)]
struct P {
    x: i32,
    f: f64,
}
struct S {
    pos: Option<P>,
    pair: (P, P),
    v: Vec<P>,
}
fn say(n: usize) -> usize {
    println!("say {n}");
    n
}
fn val(n: i32) -> i32 {
    println!("val {n}");
    n
}
fn slot(v: &mut Vec<i32>) -> &mut i32 {
    println!("slot");
    &mut v[0]
}
fn depth(n: u64) -> u64 {
    if n == 0 {
        0
    } else {
        1 + depth(n - 1)
    }
}
enum Tree {
    Leaf,
    Node(Box<Tree>, i32),
}
fn tall(t: &Tree) -> usize {
    match t {
        Tree::Leaf => 0,
        Tree::Node(n, _) => 1 + tall(n),
    }
}
fn main() {
    let mut v = vec![1, 2, 3];
    v[say(1)] = val(9);
    v[say(2)] += val(5);
    *slot(&mut v) = val(7);
    *slot(&mut v) += val(1);
    println!("{v:?}");
    let (a, b) = (val(1), val(2));
    println!("{}", a + b);
    let t = P {
        f: {
            val(3);
            1.0
        },
        x: val(4),
    };
    println!("{t:?}");
    let mut s = S {
        pos: Some(P { x: 1, f: 0.5 }),
        pair: (P { x: 1, f: 0.0 }, P { x: 2, f: 0.0 }),
        v: vec![P { x: 5, f: 0.0 }; 2],
    };
    if let Some(mut p) = s.pos {
        p.x += 10;
        println!("{p:?} {:?}", s.pos);
    }
    let Some(q) = s.pos else { return };
    s.pos.as_mut().unwrap().x = 77;
    println!("{q:?} {:?}", s.pos);
    let (l, mut r) = s.pair;
    s.pair.0.x = 50;
    r.x = 60;
    println!("{l:?} {r:?} {:?}", s.pair);
    for mut p in s.v.clone() {
        p.x = 0;
    }
    for &p in &s.v {
        let mut z = p;
        z.x = 9;
    }
    let w = s.v[0];
    s.v[0].x = 6;
    println!("{w:?} {:?}", s.v);
    match s.pos {
        Some(p) => {
            s.pos = None;
            println!("{p:?} {:?}", s.pos);
        }
        None => {}
    }
    let c = [s.pair.0; 2];
    let mut d = c;
    d[0].x = -1;
    println!("{c:?} {d:?}");
    let f = |mut p: P| {
        p.x *= 2;
        p
    };
    println!("{:?} {:?}", f(l), l);
    let n = P { x: 1, f: f64::NAN };
    println!(
        "{} {} {} {}",
        n == n,
        vec![f64::NAN] == vec![f64::NAN],
        Some(1.5) == Some(1.5),
        (1, f64::NAN) != (1, f64::NAN)
    );
    println!("{}", depth(60_000));
    let mut t = Tree::Leaf;
    for i in 0..20_000 {
        t = Tree::Node(Box::new(t), i);
    }
    println!("{}", tall(&t));
    std::process::exit(if tall(&t) > 5 { 4 } else { 0 });
}
