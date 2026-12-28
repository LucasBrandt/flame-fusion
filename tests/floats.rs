// Floating point down to the last bit: the maths functions, printing and parsing, on random inputs.
// The last digits of the maths functions are those of the machine that made floats.out (macOS, arm64).
// A line is a digest of all the answers; DETAIL prints them one by one.
struct Digest {
    name: String,
    hash: u64,
    count: usize,
}

const DETAIL: bool = false;
const ROUNDS: usize = 300;

impl Digest {
    fn new(name: &str) -> Self {
        Digest { name: name.to_string(), hash: 0xcbf29ce484222325, count: 0 }
    }

    fn see(&mut self, args: &str, x: u64) {
        if DETAIL {
            println!("{} {} {} {:x}", self.name, self.count, args, x);
        }
        self.hash = (self.hash ^ x).wrapping_mul(0x100000001b3);
        self.count += 1;
    }

    fn text(&mut self, s: &str) {
        if DETAIL {
            println!("{} {}", self.name, s);
        }
        for b in s.bytes() {
            self.hash = (self.hash ^ b as u64).wrapping_mul(0x100000001b3);
        }
        self.count += 1;
    }

    fn done(self) {
        println!("{} {:016x} {}", self.name, self.hash, self.count);
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

macro_rules! float {
    ($t:ident $bits:ident $shift:expr) => {{
        let name = stringify!($t);
        // Half from everywhere, NaN included; half of a size people use.
        fn pick(r: &mut Rng) -> $t {
            let n = r.next();
            match n % 8 {
                0..=2 => $t::from_bits((r.next() >> $shift) as $bits),
                3 => [0.0, -0.0, 1.0, -1.0, 0.5, 2.0, $t::INFINITY, $t::MAX, $t::MIN_POSITIVE, 2.5, 180.0][(n >> 8) as usize % 11],
                4 => (n >> 40) as $t / 65536.0 - 128.0,
                _ => (n >> 34) as i32 as $t / 268435456.0 - 2.0,
            }
        }
        // NaN's sign and payload are up to the hardware.
        fn bits(x: $t) -> u64 { if x.is_nan() { 1 } else { x.to_bits() as u64 } }
        let mut unary: Vec<(&str, fn($t) -> $t)> = Vec::new();
        unary.push(("sin", |x| x.sin()));
        unary.push(("cos", |x| x.cos()));
        unary.push(("tan", |x| x.tan()));
        unary.push(("asin", |x| x.asin()));
        unary.push(("acos", |x| x.acos()));
        unary.push(("atan", |x| x.atan()));
        unary.push(("sinh", |x| x.sinh()));
        unary.push(("cosh", |x| x.cosh()));
        unary.push(("tanh", |x| x.tanh()));
        unary.push(("asinh", |x| x.asinh()));
        unary.push(("acosh", |x| x.acosh()));
        unary.push(("atanh", |x| x.atanh()));
        unary.push(("exp", |x| x.exp()));
        unary.push(("exp2", |x| x.exp2()));
        unary.push(("exp_m1", |x| x.exp_m1()));
        unary.push(("ln", |x| x.ln()));
        unary.push(("log2", |x| x.log2()));
        unary.push(("log10", |x| x.log10()));
        unary.push(("ln_1p", |x| x.ln_1p()));
        unary.push(("cbrt", |x| x.cbrt()));
        unary.push(("sqrt", |x| x.sqrt()));
        unary.push(("floor", |x| x.floor()));
        unary.push(("ceil", |x| x.ceil()));
        unary.push(("round", |x| x.round()));
        unary.push(("trunc", |x| x.trunc()));
        unary.push(("round_ties_even", |x| x.round_ties_even()));
        unary.push(("fract", |x| x.fract()));
        unary.push(("abs", |x| x.abs()));
        unary.push(("signum", |x| x.signum()));
        unary.push(("recip", |x| x.recip()));
        unary.push(("to_degrees", |x| x.to_degrees()));
        unary.push(("to_radians", |x| x.to_radians()));
        unary.push(("next_up", |x| x.next_up()));
        unary.push(("next_down", |x| x.next_down()));
        for (op, f) in unary {
            let mut r = Rng(0x9E3779B97F4A7C15);
            let mut d = Digest::new(&format!("{name} {op}"));
            for _ in 0..ROUNDS {
                let x = pick(&mut r);
                d.see(&format!("{x:?}"), bits(f(x)));
            }
            d.done();
        }
        let mut binary: Vec<(&str, fn($t, $t) -> $t)> = Vec::new();
        binary.push(("atan2", |x, y| x.atan2(y)));
        binary.push(("powf", |x, y| x.powf(y)));
        binary.push(("hypot", |x, y| x.hypot(y)));
        binary.push(("rem_euclid", |x, y| x.rem_euclid(y)));
        binary.push(("div_euclid", |x, y| x.div_euclid(y)));
        binary.push(("copysign", |x, y| x.copysign(y)));
        binary.push(("max", |x, y| x.max(y)));
        binary.push(("min", |x, y| x.min(y)));
        binary.push(("midpoint", |x, y| x.midpoint(y)));
        binary.push(("log", |x, y| x.log(y)));
        binary.push(("rem", |x, y| x % y));
        binary.push(("mul_add", |x, y| x.mul_add(y, 1.0 - y)));
        binary.push(("powi", |x, y| x.powi(y as i32 % 40)));
        binary.push(("arithmetic", |x, y| (x + y) * (x - y) / (y * 3.0 + x)));
        for (op, f) in binary {
            let mut r = Rng(0x9E3779B97F4A7C15);
            let mut d = Digest::new(&format!("{name} {op}"));
            for _ in 0..ROUNDS {
                let (x, y) = (pick(&mut r), pick(&mut r));
                d.see(&format!("{x:?} {y:?}"), bits(f(x, y)));
            }
            d.done();
        }
        let mut r = Rng(88172645463325252);
        let mut d = Digest::new(&format!("{name} text"));
        for i in 0..ROUNDS {
            let x = pick(&mut r);
            let s = format!("{x} {x:?} {x:e} {x:E} {:.*} {x:.0} {:.*e} {:+010.2}", i % 20, x, i % 23, x, x);
            d.text(&s);
            if !x.is_nan() {
                assert_eq!(x.to_string().parse::<$t>().unwrap().to_bits(), x.to_bits());
                assert_eq!(format!("{:e}", x).parse::<$t>().unwrap().to_bits(), x.to_bits());
            }
            // Decimals that sit on or next to the halfway point between two floats.
            let digits = format!("{}.{}{}e{}", r.next(), r.next(), r.next(), r.next() as i32 % if i % 2 == 0 { 50 } else { 340 });
            d.see(&digits, digits.parse::<$t>().unwrap().to_bits() as u64);
            let exact = format!("{:.1100}", x);
            for tail in ["", "0000000000000001"] {
                if let Ok(back) = format!("{exact}{tail}").parse::<$t>() {
                    d.see("exact", bits(back));
                }
            }
            d.see("compare", x.total_cmp(&(r.next() as i32 as $t)) as i32 as u32 as u64);
            d.see("casts", (x as i32 as u32 as u64) ^ (x as u8 as u64) ^ (x as i64 as u64) ^ (x as u128 as u64) ^ (x as i128 >> 64) as u64);
            d.see("to other", (x as f32).to_bits() as u64 ^ (x as f64 * 1.1) as f32 as f64 as u64);
            d.see("from int", bits(r.next() as $t) ^ bits(r.next() as i64 as $t) ^ bits((r.next() as u128 * r.next() as u128) as $t));
        }
        d.done();
        let vals: Vec<$t> = (0..ROUNDS).map(|_| (r.next() >> 40) as $t / 7.0).collect();
        println!("{name} {:?} {:?} {:?}", vals.iter().sum::<$t>(), vals[..9].iter().product::<$t>(), Vec::<$t>::new().iter().sum::<$t>());
        println!("{:?}", [$t::MAX, $t::MIN, $t::EPSILON, $t::MIN_POSITIVE]);
        use std::$t::consts::*;
        println!("{:?}", [PI, TAU, E, SQRT_2, LN_2, LN_10, FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6, FRAC_PI_8]);
        println!("{:?}", [FRAC_1_PI, FRAC_2_PI, FRAC_2_SQRT_PI, FRAC_1_SQRT_2, LOG2_E, LOG2_10, LOG10_E, LOG10_2, GOLDEN_RATIO, EULER_GAMMA]);
    }};
}

fn main() {
    float!(f32 u32 32);
    float!(f64 u64 0);
}
