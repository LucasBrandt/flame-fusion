// Methods of numbers and chars called as `f32::sqrt(x)`, and passed along as `f32::sqrt`, next to `x.sqrt()`.
use std::fmt::Debug;

fn same<T: Debug>(name: &str, a: T, b: T, c: T) {
    let (a, b, c) = (format!("{a:?}"), format!("{b:?}"), format!("{c:?}"));
    println!("{name} {a}{}", if a == b && b == c { "" } else { " BUT NOT BY PATH" });
}

macro_rules! one {
    ($t:ident $x:expr => $($m:ident)*) => { $({ let x: $t = $x; same(stringify!($m), x.$m(), $t::$m(x), [x].map($t::$m)[0]); })* };
}
macro_rules! two {
    ($t:ident $x:expr, $y:expr => $($m:ident)*) => { $({ let x: $t = $x; let f = $t::$m; same(stringify!($m), x.$m($y), $t::$m(x, $y), f(x, $y)); })* };
}

#[allow(deprecated)]
fn main() {
    one!(f32 0.75 => sqrt abs floor round trunc fract sin tan asin atan tanh asinh atanh exp exp2 ln log10 ln_1p cbrt recip signum is_nan is_sign_negative to_radians to_bits next_up sin_cos classify to_le_bytes);
    two!(f32 -7.25, 2.0 => powf atan2 log hypot copysign rem_euclid div_euclid max min midpoint abs_sub);
    one!(f64 0.75 => sqrt abs floor round trunc fract sin tan asin atan tanh asinh atanh exp exp2 ln log10 ln_1p cbrt recip signum is_nan is_sign_negative to_radians to_bits next_up sin_cos classify to_le_bytes);
    two!(f64 -7.25, 2.0 => powf atan2 log hypot copysign rem_euclid div_euclid max min midpoint abs_sub);
    one!(i8 -7 => count_ones leading_zeros trailing_ones swap_bytes reverse_bits to_be_bytes);
    two!(i8 -7, 99 => checked_add checked_div wrapping_mul saturating_sub overflowing_add rem_euclid abs_diff max midpoint);
    two!(i8 3, 2 => pow checked_pow wrapping_pow saturating_pow rotate_left checked_shl wrapping_shr);
    one!(u8 200 => count_ones leading_zeros trailing_ones swap_bytes reverse_bits to_be_bytes);
    two!(u8 200, 99 => checked_add checked_div wrapping_mul saturating_sub overflowing_add rem_euclid abs_diff max midpoint);
    two!(u8 3, 2 => pow checked_pow wrapping_pow saturating_pow rotate_left checked_shl wrapping_shr);
    one!(i64 -7 => count_ones leading_zeros trailing_ones swap_bytes reverse_bits to_be_bytes);
    two!(i64 -7, 99 => checked_add checked_div wrapping_mul saturating_sub overflowing_add rem_euclid abs_diff max midpoint);
    two!(i64 3, 2 => pow checked_pow wrapping_pow saturating_pow rotate_left checked_shl wrapping_shr);
    one!(u128 200 => count_ones leading_zeros trailing_ones swap_bytes reverse_bits to_be_bytes);
    two!(u128 200, 99 => checked_add checked_div wrapping_mul saturating_sub overflowing_add rem_euclid abs_diff max midpoint);
    two!(u128 3, 2 => pow checked_pow wrapping_pow saturating_pow rotate_left checked_shl wrapping_shr);
    one!(u32 100 => is_power_of_two checked_next_power_of_two isqrt ilog2 checked_ilog10);
    one!(i32 -100 => abs signum is_negative unsigned_abs checked_neg overflowing_neg);
    one!(char 'ß' => is_alphabetic is_numeric is_uppercase len_utf8 len_utf16);
}
