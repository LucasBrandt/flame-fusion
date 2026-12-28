// Every integer operation, for every width, over the values most likely to go wrong.
// A line is a digest of all the answers; DETAIL=op prints them one by one.
use std::fmt::Debug;
use std::panic::{catch_unwind, set_hook, UnwindSafe};

struct Digest {
    name: String,
    hash: u64,
    count: usize,
}

impl Digest {
    fn new(ty: &str, op: &str) -> Self {
        Digest { name: format!("{ty} {op}"), hash: 0xcbf29ce484222325, count: 0 }
    }

    fn see<T: Debug>(&mut self, x: T) {
        let text = format!("{:?}", x);
        if DETAIL {
            println!("{} #{} {}", self.name, self.count, text);
        }
        for b in text.bytes() {
            self.hash = (self.hash ^ b as u64).wrapping_mul(0x100000001b3);
        }
        self.count += 1;
    }

    // An answer or a panic; which one it is counts too.
    fn dare<T: Debug>(&mut self, f: impl FnOnce() -> T + UnwindSafe) {
        match catch_unwind(f) {
            Ok(x) => self.see(x),
            Err(_) => self.see("panic"),
        }
    }

    fn done(self) {
        println!("{} {:016x} {}", self.name, self.hash, self.count);
    }
}

const DETAIL: bool = false;

macro_rules! pairs {
    ($t:ident, $vals:ident: $($op:ident)*) => {$({
        let mut d = Digest::new(stringify!($t), stringify!($op));
        for a in $vals { for b in $vals { d.dare(move || a.$op(b)); } }
        d.done();
    })*};
}

macro_rules! singles {
    ($t:ident, $vals:ident: $($op:ident)*) => {$({
        let mut d = Digest::new(stringify!($t), stringify!($op));
        for a in $vals { d.dare(move || a.$op()); }
        d.done();
    })*};
}

macro_rules! by_u32 {
    ($t:ident, $vals:ident, $ns:expr; $($op:ident)*) => {$({
        let mut d = Digest::new(stringify!($t), stringify!($op));
        for a in $vals { for n in $ns { d.dare(move || a.$op(n)); } }
        d.done();
    })*};
}

macro_rules! common {
    ($t:ident, $vals:ident) => {
        pairs!($t, $vals: wrapping_add wrapping_sub wrapping_mul wrapping_div wrapping_div_euclid wrapping_rem
            wrapping_rem_euclid checked_add checked_sub checked_mul checked_div checked_div_euclid checked_rem
            checked_rem_euclid saturating_add saturating_sub saturating_mul saturating_div overflowing_add
            overflowing_sub overflowing_mul overflowing_div overflowing_div_euclid overflowing_rem
            overflowing_rem_euclid strict_add strict_sub strict_mul strict_div strict_div_euclid strict_rem
            strict_rem_euclid div_euclid rem_euclid abs_diff midpoint ilog checked_ilog);
        singles!($t, $vals: wrapping_neg checked_neg overflowing_neg strict_neg isqrt ilog2 ilog10 checked_ilog2
            checked_ilog10 count_ones count_zeros leading_zeros trailing_zeros leading_ones trailing_ones
            swap_bytes reverse_bits to_be to_le to_be_bytes to_le_bytes to_ne_bytes isolate_highest_one
            isolate_lowest_one highest_one lowest_one);
        by_u32!($t, $vals, [0u32, 1, 2, 7, 8, 31, 64, 127, 128, 129, 200, 1 << 31, u32::MAX]; wrapping_shl wrapping_shr
            checked_shl checked_shr overflowing_shl overflowing_shr strict_shl strict_shr unbounded_shl unbounded_shr
            rotate_left rotate_right pow wrapping_pow checked_pow saturating_pow overflowing_pow strict_pow);
        let mut d = Digest::new(stringify!($t), "operators");
        for a in $vals {
            for b in $vals {
                d.dare(move || a + b);
                d.dare(move || a - b);
                d.dare(move || a * b);
                d.dare(move || a / b);
                d.dare(move || a % b);
                d.dare(move || a << b);
                d.dare(move || a >> b);
                d.see((a & b, a | b, a ^ b, !a, a < b, a.cmp(&b), a.max(b), a.min(b)));
            }
            d.see((a as i8, a as u8, a as i16, a as u16, a as i32, a as u32, a as i64, a as u64, a as i128, a as u128));
            d.see((a as isize, a as usize, a as f32, a as f64));
            d.see((i8::try_from(a), u8::try_from(a), i32::try_from(a), u64::try_from(a), u128::try_from(a)));
            d.see(($t::from_be(a), $t::from_le(a), $t::from_be_bytes(a.to_be_bytes()), $t::from_le_bytes(a.to_le_bytes())));
        }
        d.done();
        let mut d = Digest::new(stringify!($t), "text");
        for a in $vals {
            d.see(format!("{a} {a:?} {a:+} {a:x} {a:X} {a:#b} {a:#o} {a:#010x} {a:^+9}| {a:<09}| {a:e} {a:.1E} {a:_>+12.3e}"));
            d.see(a.to_string().parse::<$t>());
            d.see(format!("{a}0").parse::<$t>());
            d.see($t::from_str_radix(&a.to_string(), 10));
            d.see($t::from_str_radix(&a.to_string(), 36));
        }
        for s in ["", "+", "-", "+5", "-5", "--5", "0x5", "5_0", " 5", "5 ", "007", "z", "٣", "+-1", "-0", "٥"] {
            d.see(s.parse::<$t>());
            d.see($t::from_str_radix(s, 16));
            d.see($t::from_str_radix(s, 2));
        }
        d.done();
        println!("{} {} {} {}", $t::MIN, $t::MAX, $t::BITS, std::mem::size_of::<$t>());
    };
}

macro_rules! signed {
    ($($t:ident $u:ident)*) => {$({
        const VALS: [$t; 14] = [$t::MIN, $t::MIN + 1, $t::MIN / 2, -10, -7, -2, -1, 0, 1, 2, 7, 10, $t::MAX - 1, $t::MAX];
        common!($t, VALS);
        singles!($t, VALS: abs unsigned_abs wrapping_abs checked_abs overflowing_abs saturating_abs saturating_neg strict_abs
            signum is_positive is_negative checked_isqrt cast_unsigned);
        let mut d = Digest::new(stringify!($t), "mixed");
        for a in VALS {
            for b in VALS {
                let b = b as $u;
                d.see((a.wrapping_add_unsigned(b), a.wrapping_sub_unsigned(b), a.checked_add_unsigned(b), a.checked_sub_unsigned(b)));
                d.see((a.saturating_add_unsigned(b), a.saturating_sub_unsigned(b)));
                d.see((a.overflowing_add_unsigned(b), a.overflowing_sub_unsigned(b)));
                d.dare(move || a.strict_add_unsigned(b));
                d.dare(move || a.strict_sub_unsigned(b));
            }
        }
        d.done();
    })*};
}

macro_rules! unsigned {
    ($($t:ident $s:ident)*) => {$({
        const VALS: [$t; 12] = [0, 1, 2, 3, 7, 10, 100, $t::MAX / 2, $t::MAX / 2 + 1, $t::MAX - 2, $t::MAX - 1, $t::MAX];
        common!($t, VALS);
        pairs!($t, VALS: div_ceil next_multiple_of checked_next_multiple_of is_multiple_of checked_signed_diff);
        singles!($t, VALS: is_power_of_two next_power_of_two checked_next_power_of_two cast_signed bit_width);
        let mut d = Digest::new(stringify!($t), "mixed");
        for a in VALS {
            for b in VALS {
                let c = b as $s;
                d.see((a.wrapping_add_signed(c), a.wrapping_sub_signed(c), a.checked_add_signed(c), a.checked_sub_signed(c)));
                d.see((a.saturating_add_signed(c), a.saturating_sub_signed(c)));
                d.see((a.overflowing_add_signed(c), a.overflowing_sub_signed(c)));
                d.dare(move || a.strict_add_signed(c));
                d.dare(move || a.strict_sub_signed(c));
                d.see((a.carrying_add(b, false), a.carrying_add(b, true), a.borrowing_sub(b, false), a.borrowing_sub(b, true)));
                d.see((a.carrying_mul(b, a), a.carrying_mul_add(b, a, b)));
                d.see((a.funnel_shl(b, 3), a.funnel_shr(b, 5)));
            }
        }
        d.done();
    })*};
}

fn main() {
    set_hook(Box::new(|_| {}));
    signed!(i8 u8 i16 u16 i32 u32 i64 u64 i128 u128 isize usize);
    unsigned!(u8 i8 u16 i16 u32 i32 u64 i64 u128 i128 usize isize);
}
