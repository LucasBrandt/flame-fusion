// Integers of all sizes, mostly with the checks for overflow that a debug build has.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn collatz(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

fn power(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut r = 1;
    while exp > 0 {
        if exp & 1 == 1 {
            r = (r as u128 * base as u128 % modulus as u128) as u64;
        }
        base = (base as u128 * base as u128 % modulus as u128) as u64;
        exp >>= 1;
    }
    r
}

fn primes(n: usize) -> usize {
    let mut sieve = vec![true; n + 1];
    sieve[0] = false;
    sieve[1] = false;
    let mut i = 2;
    while i * i <= n {
        if sieve[i] {
            let mut j = i * i;
            while j <= n {
                sieve[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    sieve.iter().filter(|p| **p).count()
}

fn digits(mut n: u32) -> i32 {
    let mut sum = 0i32;
    while n > 0 {
        sum += (n % 10) as i32;
        n /= 10;
    }
    sum
}

fn fib(n: u32) -> u32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

fn main() {
    let mut sum = 0;
    for a in 1..400 {
        for b in 1..400 {
            sum += gcd(a, b);
        }
    }
    println!("{sum}");
    println!("{:?}", (1..12_000).map(|n| (collatz(n), n)).max());
    println!("{}", (1..1000).map(|n| power(n, 0xffff_ffff_ffff, 0xffff_ffff_ffff_ffc5)).fold(0, |a, b| a ^ b));
    println!("{}", primes(1_500_000));
    println!("{}", (0..200_000).map(digits).sum::<i32>());
    println!("{}", fib(25));
    let (mut x, mut y) = (0i64, 0i64);
    for i in 0..400_000i64 {
        x = (x * 31 + i) % 1_000_003;
        y -= x - 500_000;
    }
    println!("{x} {y}");
}
