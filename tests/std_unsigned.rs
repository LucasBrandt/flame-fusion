#![allow(invalid_atomic_ordering, arithmetic_overflow, unconditional_panic, deprecated)]
use std::panic::{catch_unwind, AssertUnwindSafe};
macro_rules! p { ($($e:expr),* $(,)?) => { $( match catch_unwind(AssertUnwindSafe(|| $e)) { Ok(x) => println!("{} = {:?}", stringify!($e).split_whitespace().collect::<String>(), x), Err(_) => println!("{} panicked", stringify!($e).split_whitespace().collect::<String>()) } )* } }
fn main() {
 p!(f64::NEG_INFINITY.powf(0.5), f64::NEG_INFINITY.powf(-1.5), f64::NEG_INFINITY.powf(3.0), (-8.0f64).powf(0.5));
 macro_rules! ints { ($($t:ty: $($x:expr),*;)*) => { $( $( { let x: $t = $x; println!("--- {} {}", stringify!($t), x);
   p!(x.next_power_of_two(), x.checked_next_power_of_two(), x.is_power_of_two(), x.isqrt(), x.checked_neg(), x.wrapping_neg(), x.overflowing_neg(), x.midpoint(3), x.abs_diff(<$t>::MAX), x.bit_width());
   p!(x.wrapping_shl(9), x.wrapping_shr(9), x.checked_shl(8), x.checked_shr(8), x.overflowing_shl(200), x.unbounded_shl(77), x.unbounded_shr(200), x.rotate_left(300), x.rotate_right(5), x.swap_bytes(), x.reverse_bits());
   p!(x.count_ones(), x.count_zeros(), x.leading_zeros(), x.trailing_zeros(), x.leading_ones(), x.trailing_ones(), x.to_be_bytes(), x.to_be(), x.cast_signed(), x.isolate_highest_one(), x.isolate_lowest_one(), x.highest_one());
   for o in [0 as $t, 1, 2, 10, <$t>::MAX] { println!("with {o}");
     p!(x.wrapping_div(o), x.wrapping_rem(o), x.wrapping_div_euclid(o), x.wrapping_rem_euclid(o), x.checked_div(o), x.checked_rem(o), x.div_euclid(o), x.rem_euclid(o), x / o, x % o);
     p!(x.saturating_div(o), x.saturating_mul(o), x.saturating_sub(o), x.overflowing_div(o), x.overflowing_rem(o), x.checked_ilog(o), x.ilog(o), x.div_ceil(o), x.next_multiple_of(o), x.checked_next_multiple_of(o), x.is_multiple_of(o));
     p!(x.strict_div(o), x.strict_rem(o), x.strict_add(o), x.strict_mul(o), x.strict_sub(o), x.carrying_add(o, true), x.borrowing_sub(o, true), x.carrying_mul(o, 3), x.checked_signed_diff(o));
     p!(x.funnel_shl(o, 3), x.funnel_shr(o, 3), x.funnel_shl(o, 200));
     p!(x.checked_add_signed(-1), x.saturating_add_signed(-1), x.wrapping_add_signed(-1), x.overflowing_add_signed(-1), x.saturating_sub_signed(-1), x.checked_sub_signed(-1), x.strict_add_signed(-1));
   }
   p!(x.pow(3), x.checked_pow(5), x.wrapping_pow(5), x.saturating_pow(5), x.overflowing_pow(5), x.ilog2(), x.ilog10(), x.checked_ilog2(), x.strict_shl(100), x.strict_neg());
   } )* )* } }
 ints! { u8: 0, 129; u128: u128::MAX; }
 p!("".parse::<i32>(), "-".parse::<i32>(), "+".parse::<u8>(), "+5".parse::<u8>(), "-0".parse::<u8>(), "-1".parse::<u8>(), "256".parse::<u8>(), "-129".parse::<i8>(), "1_0".parse::<i32>(), " 1".parse::<i32>(), "1\n".parse::<i32>(), "１".parse::<i32>());
 p!(i32::from_str_radix("zz", 36), i32::from_str_radix("1", 37), i32::from_str_radix("1", 1), u8::from_str_radix("-ff", 16), i8::from_str_radix("-80", 16));
 p!(u8::try_from(300i32), i8::try_from(200u8), char::try_from(0xd800u32), u8::try_from('é'), u8::try_from('ā'), u16::try_from('😀'), char::from_u32(0x110000), char::from_digit(9, 37), 'z'.to_digit(37), 'z'.to_digit(36), 'Z'.to_digit(36), 'a'.is_digit(10), '1'.to_digit(1));
 p!("true".parse::<bool>(), "True".parse::<bool>(), "".parse::<char>(), "ab".parse::<char>(), "".parse::<f64>(), "x".parse::<f64>());
 macro_rules! d { ($($e:expr),*) => { $( println!("{}", $e.err().unwrap()); )* } }
 d!("".parse::<i32>(), "a".parse::<i32>(), "300".parse::<u8>(), "-300".parse::<i8>(), "".parse::<f64>(), "x".parse::<f64>(), "x".parse::<bool>(), "".parse::<char>(), "ab".parse::<char>(), u8::try_from(300), char::try_from(0xd800u32), u8::try_from('ā'), "0".parse::<std::num::NonZeroU8>(), std::num::NonZeroU8::try_from(0u8), <[i32; 2]>::try_from(vec![1].as_slice()), std::str::from_utf8(&[65, 0xff]), std::str::from_utf8(&[0xe2, 0x82]), String::from_utf8(vec![0xff]), String::from_utf16(&[0xd800]), std::cell::RefCell::new(1).try_borrow_mut().map(|_| Err::<i32, _>("x")).unwrap(), std::ffi::CString::new("a\0b"), std::ffi::CStr::from_bytes_with_nul(b"ab"), std::ffi::CStr::from_bytes_with_nul(b"a\0b\0"), std::ffi::CStr::from_bytes_until_nul(b"a"));
}
