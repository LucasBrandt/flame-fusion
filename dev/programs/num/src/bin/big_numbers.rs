//! Factorials, fibonacci, modular powers and exact fractions.
use num_bigint::{BigInt, BigUint, Sign, ToBigInt};
use num_integer::Integer;
use num_rational::{BigRational, Ratio};
use num_traits::{FromPrimitive, Num, One, Pow, Signed, ToPrimitive, Zero};

fn factorial(n: u32) -> BigUint {
    (1..=n).fold(BigUint::one(), |acc, x| acc * x)
}
fn fibonacci(n: usize) -> BigUint {
    let (mut a, mut b) = (BigUint::zero(), BigUint::one());
    for _ in 0..n {
        let next = &a + &b;
        a = std::mem::replace(&mut b, next);
    }
    a
}
fn power<T: Num + Clone>(base: T, mut n: u32) -> T {
    let (mut result, mut square) = (T::one(), base);
    while n > 0 {
        if n % 2 == 1 {
            result = result * square.clone();
        }
        square = square.clone() * square;
        n /= 2;
    }
    result
}

fn main() {
    println!("30! = {}", factorial(30));
    println!("fib(200) = {}", fibonacci(200));
    let p = BigUint::parse_bytes(b"170141183460469231731687303715884105727", 10).unwrap();
    println!("2^(p-1) mod p = {}", BigUint::from(2u8).modpow(&(&p - 1u8), &p));
    println!("{} bits, {:x}", p.bits(), p);
    println!("{} {} {}", power(3i64, 13), power(1.5f64, 4), power(BigInt::from(-7), 21));
    let a: BigInt = "-123456789012345678901234567890".parse().unwrap();
    let (q, r) = a.div_mod_floor(&97.to_bigint().unwrap());
    println!("{q} {r} {:?} {}", a.sign() == Sign::Minus, a.abs().sqrt());
    println!("{:?} {:?}", a.to_i64(), BigInt::from_f64(1e20).unwrap());
    println!("{} {}", 48u32.gcd(&36), 21u64.lcm(&6));
    println!("{:?} {}", 240i32.extended_gcd(&46), 7.is_odd());
    let h: Ratio<i64> = (1..=10).map(|n| Ratio::new(1, n)).sum();
    println!("H(10) = {h} = {:.6}", h.to_f64().unwrap());
    println!("{} {} {}", Ratio::new(6, -4), Ratio::new(7, 2).floor(), Ratio::new(7, 2).fract() + 1);
    let mut e = BigRational::zero();
    for n in 0..15u32 {
        e += BigRational::new(1.into(), factorial(n).into());
    }
    println!("e = {e} = {}", e.to_f64().unwrap());
    println!("{:?}", BigUint::from(1000u32).to_radix_be(7));
    println!("{}", Pow::pow(BigUint::from(12u8), 20u32));
}
