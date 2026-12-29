struct D(i32);
impl Drop for D {
    fn drop(&mut self) {
        print!("d{} ", self.0)
    }
}
fn find(v: &[Vec<i32>], t: i32) -> Option<(usize, usize)> {
    for (i, r) in v.iter().enumerate() {
        for (j, x) in r.iter().enumerate() {
            if *x == t {
                return Some((i, j));
            }
        }
    }
    None
}
fn never(x: i32) -> i32 {
    'o: loop {
        let y = if x > 3 { break 'o 1 } else { x };
        let z = y > 2 && break 'o 2;
        let Some(w) = (if y == 0 { None } else { Some(y) }) else { break 'o 3 };
        if z || w == 1 {
            break 5;
        }
        return w * 100;
    }
}
fn main() {
    let mut arr = [1, 2, 3];
    for x in arr {
        arr[0] += x;
        arr[2] = 9;
        print!("{x} ");
    }
    println!("{arr:?}");
    let mut o = Some(3);
    for x in o {
        o = None;
        print!("{x} ");
    }
    println!("{o:?}");
    for c in 'X'..='c' {
        print!("{c}");
    }
    for c in ('y'..'~').rev() {
        print!("{c}");
    }
    for c in '\u{7d}'..'\u{83}' {
        print!("{} ", c as u32);
    }
    println!();
    println!("{} {}", ('\u{d7fe}'..='\u{e001}').count(), ('a'..='z').contains(&'Q'));
    println!("{:?} {}", find(&[vec![1, 2], vec![3, 4]], 4), (0..6).map(never).map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    let mut n = 0;
    'a: for i in 0..5 {
        let _d = D(i);
        for j in 0..5 {
            let _e = D(10 * i + j);
            if j == 1 {
                continue 'a;
            }
            if i == 2 {
                break 'a;
            }
            n += 1;
        }
    }
    println!("{n}");
    let mut i = 0;
    'w: while {
        i += 1;
        i < 10
    } {
        'x: loop {
            loop {
                if i % 2 == 0 {
                    continue 'w;
                }
                break 'x;
            }
        }
        if i == 7 {
            break;
        }
        print!("{i} ");
    }
    println!("{i}");
    let v = 'b: {
        let _d = D(1);
        let k = 'c: {
            if n > 0 {
                break 'b 3;
            }
            break 'c 4;
        };
        k + 1
    };
    println!("{v}");
    let v: Vec<i32> = {
        let mut out = vec![];
        'p: for n in 2..30 {
            for p in &out {
                if n % p == 0 {
                    continue 'p;
                }
            }
            out.push(n);
        }
        out
    };
    println!("{v:?}");
    let mut it = (1..10).into_iter();
    while let Some(x) = it.next() {
        if x == 3 {
            it.nth(1);
        }
        print!("{x} ");
    }
    println!();
    let mut it = [1, 2, 3, 4, 5].iter();
    for x in it.by_ref() {
        if *x == 2 {
            break;
        }
    }
    println!("{:?}", it.collect::<Vec<_>>());
    let mut r = 0..5;
    for x in &mut r {
        if x == 2 {
            break;
        }
    }
    println!("{r:?}");
    let mut s = 0u8;
    let e = loop {
        s = match s.checked_add(100) {
            Some(s) => s,
            None => break s,
        };
    };
    println!("{e}");
    for i in (0..=u8::MAX).rev().step_by(100) {
        print!("{i} ");
    }
    for i in 250u8..=255 {
        print!("{i} ");
    }
    for i in (0..10).rev().skip(2).step_by(3) {
        print!("{i} ");
    }
    for i in 5..3 {
        print!("never{i}");
    }
    println!();
    let mut fs = vec![];
    for mut i in 0..3 {
        fs.push(move || {
            i += 1;
            i
        });
    }
    for f in &mut fs {
        f();
        print!("{} ", f());
    }
    println!();
    let mut total = 0;
    (1..=3).for_each(|x| total += x);
    println!("{total}");
    let mut fns: Vec<Box<dyn Fn() -> usize>> = vec![];
    let mut k = 0;
    loop {
        let j = k * k;
        let name = format!("n{j}");
        fns.push(Box::new(move || name.len() + j));
        k += 1;
        if k > 3 {
            break;
        }
    }
    println!("{:?}", fns.iter().map(|f| f()).collect::<Vec<_>>());
    let refs: Vec<&i32> = {
        let mut t = vec![];
        for x in &arr {
            t.push(x)
        }
        t
    };
    println!("{refs:?}");
    let mut cnt = 0;
    let mut w = vec![1, 2, 3];
    while cnt < w.len() {
        let q = w[cnt];
        if q < 3 {
            w.push(q + 2);
        }
        cnt += 1;
    }
    println!("{w:?}");
    for (i, x) in w.iter_mut().enumerate().rev() {
        if i > 2 {
            continue;
        }
        *x = i as i32
    }
    println!("{w:?}");
    for [a, b] in [[1, 2], [3, 4]] {
        print!("{} ", a * b)
    }
    for &(a, ref s) in &[(1, "x".to_string())] {
        println!("{a}{s}")
    }
    for (i, (a, b)) in [(1, 2)].into_iter().enumerate() {
        println!("{i}{a}{b}")
    }
    for _ in 0..2 {
        print!(".")
    }
    println!();
    let r = std::panic::catch_unwind(|| {
        let mut v = vec![];
        for i in 250u8.. {
            v.push(i);
            if v.len() > 9 {
                break;
            }
        }
        v
    });
    println!("{}", r.is_err());
    let x = 5;
    let y = 'q: {
        match x {
            5 => {
                if x == 5 {
                    break 'q "five";
                }
            }
            _ => break 'q "other",
        }
        "end"
    };
    println!("{y}");
    let mut z = 10;
    let q = loop {
        z -= 1;
        if z == 5 {
            break z;
        } else if z > 7 {
            continue;
        }
    };
    println!("{q}");
    let h = while z > 0 {
        z -= 2;
    };
    println!("{h:?} {z}");
}
