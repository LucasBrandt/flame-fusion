// Chains of iterators with closures, and iterators of one's own.
struct Fibonacci(u64, u64);

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let now = self.0;
        (self.0, self.1) = (self.1, (self.0 + self.1) % 1_000_007);
        Some(now)
    }
}

fn main() {
    let v: Vec<i64> = (0..200_000).map(|x| (x * 7919) % 1000 - 500).collect();
    println!("{}", v.iter().filter(|x| **x > 0).map(|x| x * x).sum::<i64>());
    println!("{:?}", v.iter().enumerate().max_by_key(|(i, x)| (**x, *i)));
    println!("{}", v.windows(3).filter(|w| w[0] < w[1] && w[1] < w[2]).count());
    println!("{}", v.chunks(4).map(|c| c.iter().copied().max().unwrap()).sum::<i64>());
    println!("{}", v.iter().zip(v.iter().skip(1)).map(|(a, b)| (a - b).abs()).fold(0, i64::max));
    println!("{}", Fibonacci(0, 1).take(200_000).filter(|x| x % 2 == 0).count());
    println!("{:?}", Fibonacci(0, 1).skip_while(|x| *x < 5000).step_by(3).take(3).collect::<Vec<_>>());
    let mut sorted = v.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    println!("{:?} {:?}", &sorted[..3], sorted.binary_search_by(|x| 0.cmp(x)).is_ok());
    let grid: Vec<Vec<i64>> = v.chunks_exact(150).map(|r| r.to_vec()).collect();
    let sums: Vec<i64> = (0..150).map(|c| grid.iter().map(|r| r[c]).sum()).collect();
    println!("{:?}", sums.iter().min());
    println!("{}", (1..500).flat_map(|a| (a..500).map(move |b| (a, b))).filter(|&(a, b)| (a * a + b * b) % 97 == 0).count());
}
