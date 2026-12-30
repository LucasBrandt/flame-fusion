use std::fmt;
use std::iter::{Product, Sum};
use std::ops::*;
use std::ptr::NonNull;

// ---- Wrapping and Saturating ----

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Wrapping<T>(pub T);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Saturating<T>(pub T);

macro_rules! by_value_and_ref {
    ($name:ident $trait:ident $method:ident $assign:ident $assign_method:ident |$a:ident, $b:ident| $e:expr) => {
        impl<T> $trait for $name<T> {
            type Output = $name<T>;
            #[at($name)]
            fn $method(self, o: $name<T>) -> $name<T> {
                let ($a, $b) = (self.0, o.0);
                $name($e)
            }
        }
        impl<T> $trait<&$name<T>> for $name<T> {
            type Output = $name<T>;
            #[at($name)]
            fn $method(self, o: &$name<T>) -> $name<T> {
                let ($a, $b) = (self.0, o.0);
                $name($e)
            }
        }
        impl<T> $trait<$name<T>> for &$name<T> {
            type Output = $name<T>;
            #[at($name)]
            fn $method(self, o: $name<T>) -> $name<T> {
                let ($a, $b) = (self.0, o.0);
                $name($e)
            }
        }
        impl<T> $trait<&$name<T>> for &$name<T> {
            type Output = $name<T>;
            #[at($name)]
            fn $method(self, o: &$name<T>) -> $name<T> {
                let ($a, $b) = (self.0, o.0);
                $name($e)
            }
        }
        impl<T> $assign for $name<T> {
            #[at($name)]
            fn $assign_method(&mut self, o: $name<T>) {
                let ($a, $b) = (self.0, o.0);
                self.0 = $e;
            }
        }
        impl<T> $assign<&$name<T>> for $name<T> {
            #[at($name)]
            fn $assign_method(&mut self, o: &$name<T>) {
                let ($a, $b) = (self.0, o.0);
                self.0 = $e;
            }
        }
        impl<T> $assign<T> for $name<T> {
            #[at($name)]
            fn $assign_method(&mut self, o: T) {
                let ($a, $b) = (self.0, o);
                self.0 = $e;
            }
        }
        impl<T> $assign<&T> for $name<T> {
            #[at($name)]
            fn $assign_method(&mut self, o: &T) {
                let ($a, $b) = (self.0, *o);
                self.0 = $e;
            }
        }
    };
}

macro_rules! shown_as_inner {
    ($name:ident $($trait:ident)*) => {$(
        impl<T: fmt::$trait> fmt::$trait for $name<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::$trait::fmt(&self.0, f)
            }
        }
    )*};
}

macro_rules! int_wrapper {
    ($name:ident) => {
        shown_as_inner!($name Debug Display Binary Octal LowerHex UpperHex);
        by_value_and_ref!($name BitAnd bitand BitAndAssign bitand_assign |a, b| a & b);
        by_value_and_ref!($name BitOr bitor BitOrAssign bitor_assign |a, b| a | b);
        by_value_and_ref!($name BitXor bitxor BitXorAssign bitxor_assign |a, b| a ^ b);

        impl<T> Not for $name<T> {
            type Output = $name<T>;
            fn not(self) -> $name<T> {
                $name(!self.0)
            }
        }
        impl<T> Not for &$name<T> {
            type Output = $name<T>;
            fn not(self) -> $name<T> {
                $name(!self.0)
            }
        }
    };
}
int_wrapper!(Wrapping);
int_wrapper!(Saturating);

by_value_and_ref!(Wrapping Add add AddAssign add_assign |a, b| a.wrapping_add(b));
by_value_and_ref!(Wrapping Sub sub SubAssign sub_assign |a, b| a.wrapping_sub(b));
by_value_and_ref!(Wrapping Mul mul MulAssign mul_assign |a, b| a.wrapping_mul(b));
by_value_and_ref!(Wrapping Div div DivAssign div_assign |a, b| a.wrapping_div(b));
by_value_and_ref!(Wrapping Rem rem RemAssign rem_assign |a, b| a.wrapping_rem(b));
by_value_and_ref!(Saturating Add add AddAssign add_assign |a, b| a.saturating_add(b));
by_value_and_ref!(Saturating Sub sub SubAssign sub_assign |a, b| a.saturating_sub(b));
by_value_and_ref!(Saturating Mul mul MulAssign mul_assign |a, b| a.saturating_mul(b));
by_value_and_ref!(Saturating Div div DivAssign div_assign |a, b| a.saturating_div(b));
by_value_and_ref!(Saturating Rem rem RemAssign rem_assign |a, b| a % b);

impl<T> Wrapping<T> {
    pub fn reverse_bits(self) -> Self {
        Wrapping(self.0.reverse_bits())
    }
}

impl<T> Saturating<T> {
    pub const MIN: Self = Saturating(T::MIN);
    pub const MAX: Self = Saturating(T::MAX);
    pub const BITS: u32 = T::BITS;

    pub fn count_ones(self) -> u32 {
        self.0.count_ones()
    }
    pub fn count_zeros(self) -> u32 {
        self.0.count_zeros()
    }
    pub fn leading_zeros(self) -> u32 {
        self.0.leading_zeros()
    }
    pub fn trailing_zeros(self) -> u32 {
        self.0.trailing_zeros()
    }
    pub fn rotate_left(self, n: u32) -> Self {
        Saturating(self.0.rotate_left(n))
    }
    pub fn rotate_right(self, n: u32) -> Self {
        Saturating(self.0.rotate_right(n))
    }
    pub fn swap_bytes(self) -> Self {
        Saturating(self.0.swap_bytes())
    }
    pub fn reverse_bits(self) -> Self {
        Saturating(self.0.reverse_bits())
    }
    pub fn from_be(x: Self) -> Self {
        Saturating(x.0.to_be())
    }
    pub fn from_le(x: Self) -> Self {
        x
    }
    pub fn to_be(self) -> Self {
        Saturating(self.0.to_be())
    }
    pub fn to_le(self) -> Self {
        self
    }
    pub fn signum(self) -> Self {
        Saturating(self.0.signum())
    }
    pub fn is_positive(self) -> bool {
        self.0.is_positive()
    }
    pub fn is_negative(self) -> bool {
        self.0.is_negative()
    }
    pub fn is_power_of_two(self) -> bool {
        self.0.is_power_of_two()
    }

    pub fn pow(self, n: u32) -> Self {
        Saturating(self.0.saturating_pow(n))
    }
    pub fn abs(self) -> Self {
        Saturating(self.0.saturating_abs())
    }
}

impl<T> Neg for Wrapping<T> {
    type Output = Wrapping<T>;
    fn neg(self) -> Wrapping<T> {
        Wrapping(self.0.wrapping_neg())
    }
}
impl<T> Neg for &Wrapping<T> {
    type Output = Wrapping<T>;
    fn neg(self) -> Wrapping<T> {
        Wrapping(self.0.wrapping_neg())
    }
}
impl<T: Neg> Neg for Saturating<T> {
    type Output = Saturating<T>;
    fn neg(self) -> Saturating<T> {
        Saturating(self.0.saturating_neg())
    }
}
impl<T: Neg> Neg for &Saturating<T> {
    type Output = Saturating<T>;
    fn neg(self) -> Saturating<T> {
        Saturating(self.0.saturating_neg())
    }
}

impl<T> Shl<usize> for Wrapping<T> {
    type Output = Wrapping<T>;
    fn shl(self, n: usize) -> Wrapping<T> {
        Wrapping(self.0.wrapping_shl(n as u32))
    }
}
impl<T> Shr<usize> for Wrapping<T> {
    type Output = Wrapping<T>;
    fn shr(self, n: usize) -> Wrapping<T> {
        Wrapping(self.0.wrapping_shr(n as u32))
    }
}
impl<T> Shl<usize> for &Wrapping<T> {
    type Output = Wrapping<T>;
    fn shl(self, n: usize) -> Wrapping<T> {
        Wrapping(self.0.wrapping_shl(n as u32))
    }
}
impl<T> Shr<usize> for &Wrapping<T> {
    type Output = Wrapping<T>;
    fn shr(self, n: usize) -> Wrapping<T> {
        Wrapping(self.0.wrapping_shr(n as u32))
    }
}
impl<T> ShlAssign<usize> for Wrapping<T> {
    fn shl_assign(&mut self, n: usize) {
        self.0 = self.0.wrapping_shl(n as u32);
    }
}
impl<T> ShrAssign<usize> for Wrapping<T> {
    fn shr_assign(&mut self, n: usize) {
        self.0 = self.0.wrapping_shr(n as u32);
    }
}

impl<T> Sum for Wrapping<T> {
    fn sum<I: Iterator<Item = Wrapping<T>>>(it: I) -> Self {
        it.fold(Wrapping(0), |a, b| a + b)
    }
}
impl<'a, T> Sum<&'a Wrapping<T>> for Wrapping<T> {
    fn sum<I: Iterator<Item = &'a Wrapping<T>>>(it: I) -> Self {
        it.fold(Wrapping(0), |a, b| a + b)
    }
}
impl<T> Product for Wrapping<T> {
    fn product<I: Iterator<Item = Wrapping<T>>>(it: I) -> Self {
        it.fold(Wrapping(1), |a, b| a * b)
    }
}
impl<'a, T> Product<&'a Wrapping<T>> for Wrapping<T> {
    fn product<I: Iterator<Item = &'a Wrapping<T>>>(it: I) -> Self {
        it.fold(Wrapping(1), |a, b| a * b)
    }
}

impl<T> Sum for Saturating<T> {
    fn sum<I: Iterator<Item = Saturating<T>>>(it: I) -> Self {
        it.fold(Saturating(0), |a, b| a + b)
    }
}
impl<'a, T> Sum<&'a Saturating<T>> for Saturating<T> {
    fn sum<I: Iterator<Item = &'a Saturating<T>>>(it: I) -> Self {
        it.fold(Saturating(0), |a, b| a + b)
    }
}
impl<T> Product for Saturating<T> {
    fn product<I: Iterator<Item = Saturating<T>>>(it: I) -> Self {
        it.fold(Saturating(1), |a, b| a * b)
    }
}
impl<'a, T> Product<&'a Saturating<T>> for Saturating<T> {
    fn product<I: Iterator<Item = &'a Saturating<T>>>(it: I) -> Self {
        it.fold(Saturating(1), |a, b| a * b)
    }
}

// ---- NonZero ----

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NonZero<T>(T);

pub type NonZeroU8 = NonZero<u8>;
pub type NonZeroU16 = NonZero<u16>;
pub type NonZeroU32 = NonZero<u32>;
pub type NonZeroU64 = NonZero<u64>;
pub type NonZeroU128 = NonZero<u128>;
pub type NonZeroUsize = NonZero<usize>;
pub type NonZeroI8 = NonZero<i8>;
pub type NonZeroI16 = NonZero<i16>;
pub type NonZeroI32 = NonZero<i32>;
pub type NonZeroI64 = NonZero<i64>;
pub type NonZeroI128 = NonZero<i128>;
pub type NonZeroIsize = NonZero<isize>;

shown_as_inner!(NonZero Debug Display Binary Octal LowerHex UpperHex LowerExp UpperExp);

#[rb("Err[Rust::ParseIntError[kind: Rust::IntErrorKind::Zero]]")]
fn zero_text<T>() -> Result<T, ParseIntError>;
#[rb("Err[Rust::TryFromIntError[Rust::IntErrorKind::Zero]]")]
fn zero_int<T>() -> Result<T, TryFromIntError>;

#[rb("($1 == 0 || :\"\\0\".equal?($1))")]
fn is_nought<T>(n: &T) -> bool;

// The address of what is not null is not zero.
#[cfg(low)]
impl<T: ?Sized> NonNull<T> {
    pub fn addr(self) -> NonZero<usize> {
        NonZero(self.as_ptr().addr())
    }
    pub fn expose_provenance(self) -> NonZero<usize> {
        self.addr()
    }
    pub fn with_addr(self, addr: NonZero<usize>) -> NonNull<T> {
        unsafe { NonNull::new_unchecked(self.as_ptr().with_addr(addr.0)) }
    }
    pub fn map_addr(self, f: impl FnOnce(NonZero<usize>) -> NonZero<usize>) -> NonNull<T> {
        self.with_addr(f(self.addr()))
    }
}

impl<T> NonZero<T> {
    pub const MIN: Self = if T::MIN == 0 { NonZero(1) } else { NonZero(T::MIN) };
    pub const MAX: Self = NonZero(T::MAX);
    pub const BITS: u32 = T::BITS;

    pub const fn new(n: T) -> Option<Self> {
        if is_nought(&n) { None } else { Some(NonZero(n)) }
    }
    pub const unsafe fn new_unchecked(n: T) -> Self {
        NonZero(n)
    }
    pub const fn get(self) -> T {
        self.0
    }
    pub fn from_str_radix(s: &str, radix: u32) -> Result<Self, ParseIntError> {
        match T::from_str_radix(s, radix)? {
            0 => zero_text(),
            n => Ok(NonZero(n)),
        }
    }

    pub fn count_ones(self) -> NonZero<u32> {
        NonZero(self.0.count_ones())
    }
    pub fn leading_zeros(self) -> u32 {
        self.0.leading_zeros()
    }
    pub fn trailing_zeros(self) -> u32 {
        self.0.trailing_zeros()
    }
    pub fn isolate_highest_one(self) -> Self {
        NonZero(self.0.isolate_highest_one())
    }
    pub fn isolate_lowest_one(self) -> Self {
        NonZero(self.0.isolate_lowest_one())
    }
    pub fn highest_one(self) -> u32 {
        self.0.highest_one().unwrap()
    }
    pub fn lowest_one(self) -> u32 {
        self.0.lowest_one().unwrap()
    }
    pub fn bit_width(self) -> NonZero<u32> {
        NonZero(self.0.bit_width())
    }
    pub fn ilog2(self) -> u32 {
        self.0.ilog2()
    }
    pub fn ilog10(self) -> u32 {
        self.0.ilog10()
    }
    pub fn is_power_of_two(self) -> bool {
        self.0.is_power_of_two()
    }
    pub fn checked_next_power_of_two(self) -> Option<Self> {
        self.0.checked_next_power_of_two().map(|n| NonZero(n))
    }
    pub fn isqrt(self) -> Self {
        NonZero(self.0.isqrt())
    }
    pub fn midpoint(self, o: Self) -> Self {
        NonZero(self.0.midpoint(o.0))
    }
    pub fn div_ceil(self, o: Self) -> Self {
        NonZero(self.0.div_ceil(o.0))
    }

    pub fn checked_add(self, o: T) -> Option<Self> {
        self.0.checked_add(o).map(|n| NonZero(n))
    }
    pub fn saturating_add(self, o: T) -> Self {
        NonZero(self.0.saturating_add(o))
    }
    pub fn checked_mul(self, o: Self) -> Option<Self> {
        self.0.checked_mul(o.0).map(|n| NonZero(n))
    }
    pub fn saturating_mul(self, o: Self) -> Self {
        NonZero(self.0.saturating_mul(o.0))
    }
    pub fn checked_pow(self, n: u32) -> Option<Self> {
        self.0.checked_pow(n).map(|n| NonZero(n))
    }
    pub fn saturating_pow(self, n: u32) -> Self {
        NonZero(self.0.saturating_pow(n))
    }

    pub fn is_positive(self) -> bool {
        self.0 > 0
    }
    pub fn is_negative(self) -> bool {
        self.0 < 0
    }
    pub fn abs(self) -> Self {
        NonZero(self.0.abs())
    }
    pub fn checked_abs(self) -> Option<Self> {
        self.0.checked_abs().map(|n| NonZero(n))
    }
    pub fn overflowing_abs(self) -> (Self, bool) {
        let (n, over) = self.0.overflowing_abs();
        (NonZero(n), over)
    }
    pub fn saturating_abs(self) -> Self {
        NonZero(self.0.saturating_abs())
    }
    pub fn wrapping_abs(self) -> Self {
        NonZero(self.0.wrapping_abs())
    }
    pub fn unsigned_abs(self) -> NonZero<<T as Num>::Unsigned> {
        NonZero(self.0.unsigned_abs())
    }
    pub fn checked_neg(self) -> Option<Self> {
        self.0.checked_neg().map(|n| NonZero(n))
    }
    pub fn overflowing_neg(self) -> (Self, bool) {
        let (n, over) = self.0.overflowing_neg();
        (NonZero(n), over)
    }
    pub fn saturating_neg(self) -> Self {
        NonZero(self.0.saturating_neg())
    }
    pub fn wrapping_neg(self) -> Self {
        NonZero(self.0.wrapping_neg())
    }
    pub fn cast_signed(self) -> NonZero<<T as Num>::Signed> {
        NonZero(self.0.cast_signed())
    }
    pub fn cast_unsigned(self) -> NonZero<<T as Num>::Unsigned> {
        NonZero(self.0.cast_unsigned())
    }
}

impl<T> FromStr for NonZero<T> {
    type Err = ParseIntError;
    fn from_str(s: &str) -> Result<Self, ParseIntError> {
        match s.parse::<T>()? {
            0 => zero_text(),
            n => Ok(NonZero(n)),
        }
    }
}

impl<T> TryFrom<T> for NonZero<T> {
    type Error = TryFromIntError;
    fn try_from(n: T) -> Result<Self, TryFromIntError> {
        if n == 0 { zero_int() } else { Ok(NonZero(n)) }
    }
}

impl<T: Neg> Neg for NonZero<T> {
    type Output = NonZero<T>;
    #[at("core/src/num/nonzero.rs:2994:1")]
    fn neg(self) -> NonZero<T> {
        NonZero(-self.0)
    }
}

impl<T> BitOr for NonZero<T> {
    type Output = NonZero<T>;
    fn bitor(self, o: NonZero<T>) -> NonZero<T> {
        NonZero(self.0 | o.0)
    }
}
impl<T> BitOr<T> for NonZero<T> {
    type Output = NonZero<T>;
    fn bitor(self, o: T) -> NonZero<T> {
        NonZero(self.0 | o)
    }
}
impl<T> BitOrAssign for NonZero<T> {
    fn bitor_assign(&mut self, o: NonZero<T>) {
        self.0 = self.0 | o.0;
    }
}
impl<T> BitOrAssign<T> for NonZero<T> {
    fn bitor_assign(&mut self, o: T) {
        self.0 = self.0 | o;
    }
}

macro_rules! from_non_zero {
    ($($t:ident)*) => {$(
        impl From<NonZero<$t>> for $t {
            fn from(n: NonZero<$t>) -> $t {
                n.0
            }
        }
        impl BitOr<NonZero<$t>> for $t {
            type Output = NonZero<$t>;
            fn bitor(self, o: NonZero<$t>) -> NonZero<$t> {
                NonZero(self | o.0)
            }
        }
    )*};
}
from_non_zero!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

macro_rules! divide_by_non_zero {
    ($($t:ident)*) => {$(
        impl Div<NonZero<$t>> for $t {
            type Output = $t;
            fn div(self, o: NonZero<$t>) -> $t {
                self / o.0
            }
        }
        impl Rem<NonZero<$t>> for $t {
            type Output = $t;
            fn rem(self, o: NonZero<$t>) -> $t {
                self % o.0
            }
        }
        impl DivAssign<NonZero<$t>> for $t {
            fn div_assign(&mut self, o: NonZero<$t>) {
                *self = *self / o.0;
            }
        }
        impl RemAssign<NonZero<$t>> for $t {
            fn rem_assign(&mut self, o: NonZero<$t>) {
                *self = *self % o.0;
            }
        }
    )*};
}
divide_by_non_zero!(u8 u16 u32 u64 u128 usize);

macro_rules! widen_non_zero {
    ($($small:ident: $($large:ident)*;)*) => {$($(
        impl From<NonZero<$small>> for NonZero<$large> {
            fn from(n: NonZero<$small>) -> Self {
                NonZero(n.0 as $large)
            }
        }
    )*)*};
}
widen_non_zero! {
    u8: u16 u32 u64 u128 usize i16 i32 i64 i128 isize;
    u16: u32 u64 u128 usize i32 i64 i128;
    u32: u64 u128 i64 i128;
    u64: u128 i128;
    i8: i16 i32 i64 i128 isize;
    i16: i32 i64 i128 isize;
    i32: i64 i128;
    i64: i128;
}

macro_rules! narrow_non_zero {
    ($($from:ident: $($to:ident)*;)*) => {$($(
        impl TryFrom<NonZero<$from>> for NonZero<$to> {
            type Error = TryFromIntError;
            fn try_from(n: NonZero<$from>) -> Result<Self, TryFromIntError> {
                Ok(NonZero(<$to>::try_from(n.0)?))
            }
        }
    )*)*};
}
narrow_non_zero! {
    u8: i8;
    u16: u8 i8 i16 isize;
    u32: u8 u16 usize i8 i16 i32 isize;
    u64: u8 u16 u32 usize i8 i16 i32 i64 isize;
    u128: u8 u16 u32 u64 usize i8 i16 i32 i64 i128 isize;
    usize: u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 isize;
    i8: u8 u16 u32 u64 u128 usize;
    i16: u8 u16 u32 u64 u128 usize i8;
    i32: u8 u16 u32 u64 u128 usize i8 i16 isize;
    i64: u8 u16 u32 u64 u128 usize i8 i16 i32 isize;
    i128: u8 u16 u32 u64 u128 usize i8 i16 i32 i64 isize;
    isize: u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128;
}
