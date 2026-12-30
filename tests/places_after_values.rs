// What is assigned is worked out before the way to where it goes, and that shows where the way ends in a panic.
use std::panic::{catch_unwind, set_hook, AssertUnwindSafe};

fn t(n: i32) -> i32 {
    print!("{n}; ");
    n
}

fn ix(n: usize) -> usize {
    print!("i{n}; ");
    n
}

#[derive(Debug)]
struct H {
    w: Vec<(i32, String)>,
    g: Vec<Vec<i32>>,
    a: [i32; 4],
    n: i32,
}

fn main() {
    set_hook(Box::new(|i| print!("{} at {} ", i.payload().downcast_ref::<String>().unwrap(), i.location().unwrap().line())));
    let ways: [fn(&mut H); 12] = [
        |h| h.w[2].0 = t(1),
        |h| h.w[2].0 += t(2),
        |h| h.g[5][0] = t(3),
        |h| h.g[1][1] -= t(4),
        |h| h.g[2][ix(1)] *= h.w[2].0 + 1,
        |h| h.w[ix(1)].0 = h.a[t(7) as usize],
        |h| h.w[3].1 = format!("{}", t(5)),
        |h| h.w[3].1 += &format!("{}", t(5)),
        |h| h.a[ix(4)] = h.g[0][ix(9)],
        |h| h.a[ix(1)] += h.g[0][ix(0)],
        |h| h.g[ix(0)][ix(1)] = t(6) + h.n,
        |h| (h.g[7][0], h.n) = (t(1), t(2)),
    ];
    for f in ways {
        let mut h = H { w: vec![(1, "a".into()), (2, "b".into())], g: vec![vec![1, 2, 3], vec![], vec![4]], a: [5, 6, 7, 8], n: 9 };
        let r = catch_unwind(AssertUnwindSafe(|| f(&mut h)));
        println!("{} {:?}", r.is_ok(), h);
    }
}
