#![allow(overflowing_literals)]
fn cmp<T: PartialOrd + Copy>(a: T, b: T) -> [bool; 4] { [a < b, a <= b, a > b, a >= b] }
fn main() {
    let mut x: i32; let y: () = x = 10; println!("{x} {y:?}"); let z = { x += 1 }; println!("{x} {z:?}");
    let v = vec![x = 3, x *= 2]; println!("{x} {v:?}"); let f = |k: i32| x = k; println!("{:?}", { let mut f = f; f(4) }); println!("{x}");
    println!("{:?} {:?} {:?}", cmp(true, false), cmp(false, false), cmp((), ()));
    println!("{} {}", true < false, !(false < true) || true >= false);
    println!("{} {} {} {}", 0xffff_ffff_i32, 0xf0f0f0f0_f0f0f0f0_i64, -128i8, -2147483648i32);
    println!("{} {} {}", 300u8, -9223372036854775808i64, -170141183460469231731687303715884105728i128);
    println!("{:?} {:?} {:?}", (1, #[cfg(false)] 3, 4), [#[cfg(false)] 126, 2], { let e: [i32; 0] = [#[cfg(false)] 1]; e });
}
