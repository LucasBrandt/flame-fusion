fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}
fn sieve(n: usize) -> Vec<usize> {
    let mut s = vec![true; n + 1];
    s[0] = false;
    s[1] = false;
    let mut i = 2;
    while i * i <= n {
        if s[i] {
            let mut j = i * i;
            while j <= n {
                s[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    s.iter().enumerate().filter(|(_, &p)| p).map(|(i, _)| i).collect()
}
fn quicksort<T: PartialOrd + Clone>(v: &[T]) -> Vec<T> {
    if v.len() <= 1 {
        return v.to_vec();
    }
    let p = v[0].clone();
    let l: Vec<T> = v[1..].iter().filter(|x| **x < p).cloned().collect();
    let r: Vec<T> = v[1..].iter().filter(|x| **x >= p).cloned().collect();
    let mut o = quicksort(&l);
    o.push(p);
    o.extend(quicksort(&r));
    o
}
fn insertion(v: &mut Vec<i32>) {
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 && v[j - 1] > v[j] {
            v.swap(j - 1, j);
            j -= 1;
        }
    }
}
fn caesar(s: &str, k: u8) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + k) % 26 + b'a') as char,
            'A'..='Z' => ((c as u8 - b'A' + k) % 26 + b'A') as char,
            _ => c,
        })
        .collect()
}
fn sum_slice(v: &[i32]) -> i32 {
    match v {
        [] => 0,
        [x] => *x,
        [x, rest @ ..] => x + sum_slice(rest),
    }
}
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}
fn main() {
    println!("{} {:?}", gcd(48, 18), sieve(50));
    println!("{:?} {:?}", quicksort(&[3, 1, 2, 3]), quicksort(&["b", "a"]));
    let mut v = vec![5, 2, 9, -1];
    insertion(&mut v);
    println!("{:?}", v);
    println!("{}", caesar("Hello, World!", 3));
    println!("{}", sum_slice(&v));
    let mut r = Rng(42);
    println!("{:?}", (0..3).map(|_| r.next()).collect::<Vec<_>>());
    let mut memo = vec![None; 60];
    fn fib(n: usize, m: &mut Vec<Option<u64>>) -> u64 {
        if n < 2 {
            return n as u64;
        }
        if let Some(v) = m[n] {
            return v;
        }
        let r = fib(n - 1, m) + fib(n - 2, m);
        m[n] = Some(r);
        r
    }
    println!("{}", fib(50, &mut memo));
    let text = "one two  three\nfour";
    for (n, l) in text.lines().enumerate() {
        println!(
            "{:02}: {}",
            n + 1,
            l.split(' ')
                .map(|w| w.chars().rev().collect::<String>())
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    let mut x = 10;
    let y = {
        let z = &mut x;
        *z += 1;
        *z * 2
    };
    println!("{x} {y}");
    let t = (1, ("a", 2.5));
    let (a, (b, c)) = t;
    println!("{a}{b}{c} {}", t.1 .1);
    let mut c0 = 0;
    let mut inc = move || {
        c0 += 1;
        c0
    };
    inc();
    println!("{} {}", inc(), c0);
}
