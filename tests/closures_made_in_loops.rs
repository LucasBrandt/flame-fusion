use std::collections::HashMap;
#[derive(Debug, Clone)]
struct S {
    a: String,
    n: i32,
}
fn eat(s: S) -> usize {
    s.a.len() + s.n as usize
}
fn main() {
    let mut v: Vec<Box<dyn FnOnce() -> String>> = vec![];
    let mut i = 0;
    while i < 3 {
        let s = format!("s{i}");
        v.push(Box::new(|| s));
        i += 1;
    }
    for f in v {
        print!("{} ", f());
    }
    println!();
    let mut v: Vec<Box<dyn FnOnce() -> usize>> = vec![];
    let mut i = 0;
    loop {
        let s = S { a: "x".repeat(i), n: i as i32 };
        v.push(Box::new(|| eat(s)));
        i += 1;
        if i == 3 {
            break;
        }
    }
    for f in v {
        print!("{} ", f());
    }
    println!();
    let mut hs = vec![];
    let mut i = 0;
    while i < 3 {
        let t = vec![i; 2];
        hs.push(std::thread::spawn(|| t.into_iter().sum::<i32>()));
        i += 1;
    }
    for h in hs {
        print!("{} ", h.join().unwrap());
    }
    println!();
    let mut fs: Vec<Box<dyn Fn() -> String>> = vec![];
    let mut i = 0;
    while i < 3 {
        let s = S { a: format!("{i}"), n: i };
        let k = i;
        fs.push(Box::new(move || format!("{}{}{k}", s.a, s.n)));
        i += 1;
    }
    println!("{}", fs.iter().map(|f| f()).collect::<Vec<_>>().join(","));
    let mut its: Vec<Box<dyn Iterator<Item = i32>>> = vec![];
    let mut i = 1;
    while i < 4 {
        let k = i;
        its.push(Box::new((0..3).map(move |x| x * k)));
        let l = vec![k; 2];
        its.push(Box::new(l.into_iter().map(move |y| y + k)));
        i += 1;
    }
    for it in its {
        print!("{:?} ", it.collect::<Vec<_>>());
    }
    println!();
    let mut m: HashMap<i32, Box<dyn Fn(i32) -> i32>> = HashMap::new();
    let mut i = 0;
    while i < 2 {
        let (a, b) = (i, i * 10);
        m.insert(i, Box::new(move |x| x + a + b));
        i += 1;
    }
    println!("{} {}", m[&0](1), m[&1](1));
    let mut refs: Vec<&i32> = vec![];
    let base = [1, 2, 3];
    let mut i = 0;
    while i < 3 {
        let r = &base[i];
        refs.push(r);
        i += 1;
    }
    println!("{refs:?}");
    let mut a = [0; 3];
    {
        let mut cells: Vec<&mut i32> = vec![];
        let mut rest = &mut a[..];
        while let Some((h, t)) = std::mem::take(&mut rest).split_first_mut() {
            cells.push(h);
            rest = t;
        }
        for (i, c) in cells.into_iter().enumerate() {
            *c = i as i32 + 1;
        }
    }
    println!("{a:?}");
    let mut opts: Vec<Option<Box<dyn FnOnce() -> S>>> = vec![];
    let mut i = 0;
    while i < 2 {
        let s = S { a: String::new(), n: i };
        const O: Option<i32> = Some(5);
        opts.push(Some(Box::new(|| {
            let mut s = s;
            s.n += O.unwrap_or(0);
            s
        })));
        i += 1;
    }
    for o in opts {
        println!("{:?}", o.map(|f| f()));
    }
    let mut n = 0;
    let r: Vec<i32> = std::iter::from_fn(|| {
        n += 1;
        if n < 4 {
            Some(n)
        } else {
            None
        }
    })
    .collect();
    println!("{r:?} {n}");
    let s = S { a: "q".into(), n: 1 };
    let f = || {
        let S { a, n } = s;
        format!("{a}{n}")
    };
    println!("{}", f());
    let mut p = (1, String::from("z"));
    let g = |x: &mut (i32, String)| {
        x.0 += 1;
        x.1.push('!');
    };
    g(&mut p);
    g(&mut p);
    println!("{p:?}");
    let mut c = S { a: "c".into(), n: 0 };
    let mut add = |k| {
        c.n += k;
        c.a.push('+');
    };
    add(1);
    add(2);
    println!("{c:?}");
    let mut count = 0;
    let mut step = || {
        count += 1;
        count
    };
    let t = (step(), step(), step());
    println!("{t:?} {count}");
}
