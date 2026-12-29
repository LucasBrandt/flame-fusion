//! Parallel iterators over text and numbers; everything printed is independent of the order of work.
use rayon::prelude::*;
use std::collections::HashMap;

fn is_prime(n: u32) -> bool {
    n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn quick_sort<T: PartialOrd + Send>(v: &mut [T]) {
    if v.len() <= 1 {
        return;
    }
    let pivot = v.len() - 1;
    let mut store = 0;
    for i in 0..pivot {
        if v[i] <= v[pivot] {
            v.swap(i, store);
            store += 1;
        }
    }
    v.swap(store, pivot);
    let (left, right) = v.split_at_mut(store);
    rayon::join(|| quick_sort(left), || quick_sort(&mut right[1..]));
}

fn main() {
    let text = "the cat sat on the mat and the dog sat on the cat";
    let counts = text
        .par_split_whitespace()
        .fold(HashMap::new, |mut m: HashMap<&str, usize>, w| {
            *m.entry(w).or_insert(0) += 1;
            m
        })
        .reduce(HashMap::new, |mut a, b| {
            for (w, n) in b {
                *a.entry(w).or_insert(0) += n;
            }
            a
        });
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.par_sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{sorted:?}");

    let primes = (1..2000u32).into_par_iter().filter(|n| is_prime(*n)).count();
    println!("{primes} primes");
    let squares: Vec<u64> = (0..10u64).into_par_iter().map(|x| x * x).collect();
    println!("{squares:?} {}", squares.par_iter().sum::<u64>());

    let mut v: Vec<i32> = (0..50).map(|i| (i * 37) % 101).collect();
    quick_sort(&mut v);
    println!("{v:?}");
    let mut grid = vec![0u8; 24];
    grid.par_chunks_mut(8).enumerate().for_each(|(row, line)| {
        for (col, cell) in line.iter_mut().enumerate() {
            *cell = (row * col) as u8;
        }
    });
    println!("{grid:?}");
    println!("{:?} {:?}", v.par_iter().max(), v.par_iter().position_any(|x| *x == 37).is_some());
    let r: Result<Vec<i32>, _> = ["1", "2", "x"].par_iter().map(|s| s.parse::<i32>()).collect();
    println!("{}", r.unwrap_err());
}
