// casts & overflow
use std::panic::catch_unwind as cu;
fn show<T: std::fmt::Debug>(s: &str, r: std::thread::Result<T>) {
    match r {
        Ok(v) => println!("{s} {v:?}"),
        Err(e) => println!("{s} panic {:?}", e.downcast_ref::<String>().map(|s| s.as_str()).or(e.downcast_ref::<&str>().copied())),
    }
}
#[inline(never)]
fn b<T>(t: T) -> T {
    std::hint::black_box(t)
}
#[derive(Clone, Copy, Debug)]
#[repr(i8)]
enum E {
    A = -3,
    B,
    C = 100,
}
fn main() {
    println!("{} {} {} {}", b(300i32) as u8, b(-1i32) as u8, b(-1i8) as u32, b(200u8) as i8);
    println!("{} {} {} {}", b(-1.5f64) as u8, b(1e20f64) as i32, b(f64::NAN) as i32, b(-1e20) as i64);
    println!("{} {} {}", b(255u8) as char, b('é') as u8, b('é') as u32);
    println!("{} {} {}", E::A as i32, E::B as u8, E::C as i64);
    println!("{} {}", b(true) as i32, b(u64::MAX) as f32);
    println!("{} {}", b(16777217i32) as f32, b(0.1f32) as f64);
    println!("{} {}", b(i64::MIN) as i32, b(i128::MAX) as f64);
    println!("{} {}", b(u128::MAX) as f32, b(f32::MAX) as u128);
    show("add", cu(|| b(127i8) + 1));
    show("sub", cu(|| b(0u8) - 1));
    show("mul", cu(|| b(i64::MAX) * 2));
    show("neg", cu(|| -b(i32::MIN)));
    show("div", cu(|| b(1) / b(0)));
    show("rem", cu(|| b(1) % b(0)));
    show("divo", cu(|| b(i32::MIN) / b(-1)));
    show("remo", cu(|| b(i32::MIN) % b(-1)));
    show("shl", cu(|| b(1i32) << b(32)));
    show("shr", cu(|| b(1u8) >> b(8)));
    show("shl", cu(|| b(200u8) << b(1)));
    show("shln", cu(|| b(1i32) << b(-1i32)));
    show("shl", cu(|| b(1i8) << b(7)));
    show("shr", cu(|| b(-128i8) >> b(7)));
    show("not", cu(|| (!b(5u8), !b(5i32), !b(true))));
    show(
        "addas",
        cu(|| {
            let mut x = b(250u8);
            x += 10;
            x
        }),
    );
    show(
        "subas",
        cu(|| {
            let mut x = b(0usize);
            x -= 1;
            x
        }),
    );
    show(
        "mulas",
        cu(|| {
            let mut x = [b(100i8); 2];
            x[1] *= 2;
            x
        }),
    );
    show(
        "shlas",
        cu(|| {
            let mut x = b(255u8);
            x <<= 4;
            x
        }),
    );
    show(
        "shlas",
        cu(|| {
            let mut x = b(255u8);
            x <<= b(9);
            x
        }),
    );
    show("divn", cu(|| (b(-7) / 2, b(-7) % 2, b(7) / -2, b(7) % -2, (-7i32).div_euclid(2), (-7i32).rem_euclid(2))));
    show("fdiv", cu(|| (b(-7.5) % 2.0, b(7.5) % -2.0, 1.0 / b(0.0), 0.0 / b(0.0f64), b(-7.0f64) / 2.0)));
    show("sum", cu(|| [b(200u8), 100].iter().sum::<u8>()));
    show("prod", cu(|| [b(200u8), 100].iter().product::<u8>()));
    show("abs", cu(|| b(i32::MIN).abs()));
    show("pow", cu(|| b(10i32).pow(10)));
    show("ulen", cu(|| b(vec![1]).len() - 2));
    show("u-u", cu(|| (b(3u32) - b(5u32)) as i32));
    show("as", cu(|| b(3usize) as isize - 5));
    show("cp", cu(|| b(5u8) as i8 as i32 as u64 as i16));
    show("idx", cu(|| [1, 2, 3][b(3)]));
    show("sl", cu(|| b(vec![1, 2, 3])[b(2)..b(1)].len()));
    show("sl", cu(|| b("héy")[b(2)..].len()));
    show("range", cu(|| (b(250u8)..=255).count()));
    show("range", cu(|| (b(250u8)..=255).map(|x| x as u32).sum::<u32>()));
    show("f32", cu(|| b(0.1f32) + b(0.2f32)));
    show(
        "f32",
        cu(|| {
            let mut x = b(0.1f32);
            x += 0.2;
            x *= 3.0;
            x as f64
        }),
    );
    show("f32", cu(|| (b(1.0f32) / 3.0, b(16777216.0f32) + 1.0, b(1e38f32) * 10.0, -b(0.0f32))));
    show("u128", cu(|| b(u128::MAX) + 1));
    show("i128", cu(|| b(i128::MIN) - 1));
    show("u64mul", cu(|| b(u64::MAX).wrapping_mul(b(u64::MAX))));
    show("ch", cu(|| (b('a')..='e').rev().collect::<String>()));
    show("ch", cu(|| b(97u8 as char) as u32 as f32));
    show("bits", cu(|| (b(0xF0u8) & 0x3C | 1 ^ 0xFF, b(-8i32) & 0xFF, b(-8i32) ^ 3, b(-8i32) | 3, b(true) ^ true, b(true) & false)));
    show("chr", cu(|| char::from_digit(b(7), 10)));
    show("isz", cu(|| (b(-1isize) as usize, b(usize::MAX) as i32, b(1u64 << 63) as i64)));
}
