use std::fmt;
use std::hash::{Hash, Hasher};
use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

const NANOS: u128 = 1_000_000_000;
const LIMIT: u128 = 18_446_744_073_709_551_616_000_000_000; // 2^64 seconds

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Duration {
    ns: u128,
}

impl std::hash::Hash for Duration {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        h.write_u64(self.as_secs());
        h.write_u32(self.subsec_nanos());
    }
}

#[rb("(Rational($1) * 1_000_000_000).round(half: :even)")]
fn exact_nanos(secs: f64) -> u128;

// As the seconds and nanoseconds that std keeps.
impl Hash for Duration {
    fn hash<H: Hasher>(&self, h: &mut H) {
        h.write_u64(self.as_secs());
        h.write_u32(self.subsec_nanos());
    }
}

impl Duration {
    pub const ZERO: Duration = Duration { ns: 0 };
    pub const MAX: Duration = Duration { ns: LIMIT - 1 };

    const fn within(ns: u128, message: &str) -> Duration {
        if ns >= LIMIT {
            panic!("{}", message);
        }
        Duration { ns }
    }

    #[at("core/src/time.rs:283:18")]
    pub const fn new(secs: u64, nanos: u32) -> Duration {
        Duration::within(secs as u128 * NANOS + nanos as u128, "adding carry-over seconds from nanoseconds should not exceed u64::MAX")
    }

    #[rb("Std::Duration[ns: $1 * 1_000_000_000]")]
    pub const fn from_secs(secs: u64) -> Duration;
    #[rb("Std::Duration[ns: $1 * 1_000_000]")]
    pub const fn from_millis(millis: u64) -> Duration;
    #[rb("Std::Duration[ns: $1 * 1000]")]
    pub const fn from_micros(micros: u64) -> Duration;
    #[rb("Std::Duration[ns: $1]")]
    pub const fn from_nanos(nanos: u64) -> Duration;

    pub const fn from_nanos_u128(nanos: u128) -> Duration {
        Duration::within(nanos, "overflow in `Duration::from_nanos_u128`")
    }

    #[at("core/src/time.rs:542:13")]
    pub const fn from_mins(mins: u64) -> Duration {
        Duration::within(mins as u128 * 60 * NANOS, "overflow in Duration::from_mins")
    }

    #[at("core/src/time.rs:512:13")]
    pub const fn from_hours(hours: u64) -> Duration {
        Duration::within(hours as u128 * 3600 * NANOS, "overflow in Duration::from_hours")
    }

    pub const fn is_zero(&self) -> bool {
        self.ns == 0
    }

    #[rb("($0.ns / 1_000_000_000)")]
    pub const fn as_secs(&self) -> u64;
    #[rb("($0.ns / 1_000_000 % 1000)")]
    pub const fn subsec_millis(&self) -> u32;
    #[rb("($0.ns / 1000 % 1_000_000)")]
    pub const fn subsec_micros(&self) -> u32;
    #[rb("($0.ns % 1_000_000_000)")]
    pub const fn subsec_nanos(&self) -> u32;
    #[rb("($0.ns / 1_000_000)")]
    pub const fn as_millis(&self) -> u128;
    #[rb("($0.ns / 1000)")]
    pub const fn as_micros(&self) -> u128;
    #[rb("$0.ns")]
    pub const fn as_nanos(&self) -> u128;

    pub const fn abs_diff(self, other: Duration) -> Duration {
        Duration { ns: self.ns.abs_diff(other.ns) }
    }

    pub const fn checked_add(self, rhs: Duration) -> Option<Duration> {
        let ns = self.ns + rhs.ns;
        if ns < LIMIT { Some(Duration { ns }) } else { None }
    }

    pub const fn saturating_add(self, rhs: Duration) -> Duration {
        self.checked_add(rhs).unwrap_or(Duration::MAX)
    }

    pub const fn checked_sub(self, rhs: Duration) -> Option<Duration> {
        if self.ns < rhs.ns { None } else { Some(Duration { ns: self.ns - rhs.ns }) }
    }

    pub const fn saturating_sub(self, rhs: Duration) -> Duration {
        self.checked_sub(rhs).unwrap_or(Duration::ZERO)
    }

    pub const fn checked_mul(self, rhs: u32) -> Option<Duration> {
        let ns = self.ns * rhs as u128;
        if ns < LIMIT { Some(Duration { ns }) } else { None }
    }

    pub const fn saturating_mul(self, rhs: u32) -> Duration {
        self.checked_mul(rhs).unwrap_or(Duration::MAX)
    }

    pub const fn checked_div(self, rhs: u32) -> Option<Duration> {
        if rhs == 0 { None } else { Some(Duration { ns: self.ns / rhs as u128 }) }
    }

    pub const fn as_secs_f64(&self) -> f64 {
        self.as_secs() as f64 + self.subsec_nanos() as f64 / 1e9
    }

    pub const fn as_secs_f32(&self) -> f32 {
        self.as_secs() as f32 + self.subsec_nanos() as f32 / 1e9f32
    }

    #[at("core/src/time.rs:1052:23")]
    pub fn from_secs_f64(secs: f64) -> Duration {
        match Duration::try_from_secs_f64(secs) {
            Ok(d) => d,
            Err(e) => panic!("{}", e),
        }
    }

    #[at("core/src/time.rs:1089:23")]
    pub fn from_secs_f32(secs: f32) -> Duration {
        match Duration::try_from_secs_f64(secs as f64) {
            Ok(d) => d,
            Err(e) => panic!("{}", e),
        }
    }

    pub fn try_from_secs_f64(secs: f64) -> Result<Duration, TryFromFloatSecsError> {
        if secs < 0.0 {
            return Err(TryFromFloatSecsError { kind: TryFromFloatSecsErrorKind::Negative });
        }
        if !(secs < 18_446_744_073_709_551_616.0) {
            return Err(TryFromFloatSecsError { kind: TryFromFloatSecsErrorKind::OverflowOrNan });
        }
        Ok(Duration { ns: exact_nanos(secs) })
    }

    pub fn try_from_secs_f32(secs: f32) -> Result<Duration, TryFromFloatSecsError> {
        Duration::try_from_secs_f64(secs as f64)
    }

    pub fn mul_f64(self, rhs: f64) -> Duration {
        Duration::from_secs_f64(rhs * self.as_secs_f64())
    }

    pub fn mul_f32(self, rhs: f32) -> Duration {
        self.mul_f64(rhs as f64)
    }

    pub fn div_f64(self, rhs: f64) -> Duration {
        Duration::from_secs_f64(self.as_secs_f64() / rhs)
    }

    pub fn div_f32(self, rhs: f32) -> Duration {
        self.div_f64(rhs as f64)
    }

    pub const fn div_duration_f64(self, rhs: Duration) -> f64 {
        (self.as_secs() as f64 * 1e9 + self.subsec_nanos() as f64) / (rhs.as_secs() as f64 * 1e9 + rhs.subsec_nanos() as f64)
    }

    pub const fn div_duration_f32(self, rhs: Duration) -> f32 {
        (self.as_secs() as f32 * 1e9f32 + self.subsec_nanos() as f32) / (rhs.as_secs() as f32 * 1e9f32 + rhs.subsec_nanos() as f32)
    }
}

impl Add for Duration {
    type Output = Duration;
    #[at("core/src/time.rs:1397:31")]
    fn add(self, rhs: Duration) -> Duration {
        self.checked_add(rhs).expect("adding durations should not exceed u64::MAX")
    }
}

impl AddAssign for Duration {
    fn add_assign(&mut self, rhs: Duration) {
        *self = *self + rhs;
    }
}

impl Sub for Duration {
    type Output = Duration;
    #[at("core/src/time.rs:1417:31")]
    fn sub(self, rhs: Duration) -> Duration {
        self.checked_sub(rhs).expect("subtracting durations should not be negative")
    }
}

impl SubAssign for Duration {
    fn sub_assign(&mut self, rhs: Duration) {
        *self = *self - rhs;
    }
}

impl Mul<u32> for Duration {
    type Output = Duration;
    #[at("core/src/time.rs:1437:31")]
    fn mul(self, rhs: u32) -> Duration {
        self.checked_mul(rhs).expect("multiplying duration by scalar should not exceed u64::MAX")
    }
}

impl Mul<Duration> for u32 {
    type Output = Duration;
    fn mul(self, rhs: Duration) -> Duration {
        rhs * self
    }
}

impl MulAssign<u32> for Duration {
    fn mul_assign(&mut self, rhs: u32) {
        *self = *self * rhs;
    }
}

impl Div<u32> for Duration {
    type Output = Duration;
    fn div(self, rhs: u32) -> Duration {
        self.checked_div(rhs).expect("divisor should not be zero")
    }
}

impl DivAssign<u32> for Duration {
    fn div_assign(&mut self, rhs: u32) {
        *self = *self / rhs;
    }
}

impl Sum for Duration {
    #[at("core/src/time.rs:1513:9")]
    fn sum<I: Iterator<Item = Duration>>(iter: I) -> Duration {
        iter.fold(Duration::ZERO, |a, b| a.checked_add(b).expect("sum over duration iterator should not overflow u64::MAX"))
    }
}

impl<'a> Sum<&'a Duration> for Duration {
    #[at("core/src/time.rs:1520:9")]
    fn sum<I: Iterator<Item = &'a Duration>>(iter: I) -> Duration {
        iter.fold(Duration::ZERO, |a, b| a.checked_add(*b).expect("sum over duration iterator should not overflow u64::MAX"))
    }
}

impl fmt::Debug for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let secs = self.ns / NANOS;
        let nanos = self.ns % NANOS;
        if secs > 0 {
            fmt_decimal(f, secs, nanos, NANOS / 10, "s")
        } else if nanos >= 1_000_000 {
            fmt_decimal(f, nanos / 1_000_000, nanos % 1_000_000, 100_000, "ms")
        } else if nanos >= 1000 {
            fmt_decimal(f, nanos / 1000, nanos % 1000, 100, "\u{b5}s")
        } else {
            fmt_decimal(f, nanos, 0, 1, "ns")
        }
    }
}

// `whole` and a fraction in units of a tenth of `tenth`, rounded half to even on demand.
fn fmt_decimal(f: &mut fmt::Formatter<'_>, whole: u128, fraction: u128, tenth: u128, unit: &str) -> fmt::Result {
    let mut whole = whole;
    let mut rest = fraction;
    let mut tenth = tenth;
    let mut digits = String::new();
    let wanted = f.precision().unwrap_or(9);
    while rest > 0 && digits.len() < wanted && tenth > 0 {
        digits.push_str(&(rest / tenth).to_string());
        rest %= tenth;
        tenth /= 10;
    }
    if rest > 0 && rest >= tenth * 5 {
        let last_odd = if digits.is_empty() { whole % 2 == 1 } else { digits.as_bytes()[digits.len() - 1] % 2 == 1 };
        if rest != tenth * 5 || last_odd {
            if digits.is_empty() {
                whole += 1;
            } else {
                let bumped = (digits.parse::<u128>().unwrap() + 1).to_string();
                if bumped.len() > digits.len() {
                    whole += 1;
                    digits = bumped[1..].to_string();
                } else {
                    digits = format!("{}{}", "0".repeat(digits.len() - bumped.len()), bumped);
                }
            }
        }
    }
    let sign = if f.sign_plus() { "+" } else { "" };
    let shown = match f.precision() {
        Some(p) => p,
        None => digits.len(),
    };
    let mut out = format!("{}{}", sign, whole);
    if shown > 0 {
        out.push('.');
        out.push_str(&digits);
        out.push_str(&"0".repeat(shown - digits.len()));
    }
    out.push_str(unit);
    pad_whole(f, &out)
}

// Pads to the width, but the precision has already been used up.
#[rb("$1.pad_whole($2)")]
fn pad_whole(f: &mut fmt::Formatter<'_>, s: &str) -> fmt::Result;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct TryFromFloatSecsError {
    kind: TryFromFloatSecsErrorKind,
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum TryFromFloatSecsErrorKind {
    Negative,
    OverflowOrNan,
}

impl fmt::Display for TryFromFloatSecsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(if self.kind == TryFromFloatSecsErrorKind::Negative {
            "cannot convert float seconds to Duration: value is negative"
        } else {
            "cannot convert float seconds to Duration: value is either too big or NaN"
        })
    }
}

impl std::error::Error for TryFromFloatSecsError {}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant {
    ns: u64,
}

#[rb("Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)")]
fn ticks() -> u64;

impl Instant {
    pub fn now() -> Instant {
        Instant { ns: ticks() }
    }

    pub fn duration_since(&self, earlier: Instant) -> Duration {
        self.saturating_duration_since(earlier)
    }

    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        if self.ns < earlier.ns { None } else { Some(Duration { ns: (self.ns - earlier.ns) as u128 }) }
    }

    pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
        self.checked_duration_since(earlier).unwrap_or_default()
    }

    pub fn elapsed(&self) -> Duration {
        Instant::now().duration_since(*self)
    }

    pub fn checked_add(&self, duration: Duration) -> Option<Instant> {
        let ns = self.ns as u128 + duration.ns;
        if ns < LIMIT / 2 { Some(Instant { ns: ns as u64 }) } else { None }
    }

    pub fn checked_sub(&self, duration: Duration) -> Option<Instant> {
        if self.ns as u128 >= duration.ns { Some(Instant { ns: self.ns - duration.ns as u64 }) } else { None }
    }
}

impl Add<Duration> for Instant {
    type Output = Instant;
    fn add(self, other: Duration) -> Instant {
        self.checked_add(other).expect("overflow when adding duration to instant")
    }
}

impl AddAssign<Duration> for Instant {
    #[at("std/src/time.rs:435:17")]
    fn add_assign(&mut self, other: Duration) {
        *self = *self + other;
    }
}

impl Sub<Duration> for Instant {
    type Output = Instant;
    fn sub(self, other: Duration) -> Instant {
        self.checked_sub(other).expect("overflow when subtracting duration from instant")
    }
}

impl SubAssign<Duration> for Instant {
    #[at("std/src/time.rs:452:17")]
    fn sub_assign(&mut self, other: Duration) {
        *self = *self - other;
    }
}

impl Sub<Instant> for Instant {
    type Output = Duration;
    fn sub(self, other: Instant) -> Duration {
        self.duration_since(other)
    }
}

impl fmt::Debug for Instant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Instant").field("tv_sec", &(self.ns / 1_000_000_000)).field("tv_nsec", &(self.ns % 1_000_000_000)).finish()
    }
}

// Nanoseconds since 1970, or before it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SystemTime {
    ns: i128,
}

pub const UNIX_EPOCH: SystemTime = SystemTime { ns: 0 };

#[rb("Process.clock_gettime(Process::CLOCK_REALTIME, :nanosecond)")]
fn wall_clock() -> i128;

impl SystemTime {
    pub const UNIX_EPOCH: SystemTime = SystemTime { ns: 0 };

    pub fn now() -> SystemTime {
        SystemTime { ns: wall_clock() }
    }

    pub fn duration_since(&self, earlier: SystemTime) -> Result<Duration, SystemTimeError> {
        if self.ns >= earlier.ns {
            Ok(Duration { ns: (self.ns - earlier.ns) as u128 })
        } else {
            Err(SystemTimeError(Duration { ns: (earlier.ns - self.ns) as u128 }))
        }
    }

    pub fn elapsed(&self) -> Result<Duration, SystemTimeError> {
        SystemTime::now().duration_since(*self)
    }

    pub fn checked_add(&self, duration: Duration) -> Option<SystemTime> {
        let ns = self.ns + duration.ns as i128;
        if ns < (LIMIT / 2) as i128 { Some(SystemTime { ns }) } else { None }
    }

    pub fn checked_sub(&self, duration: Duration) -> Option<SystemTime> {
        let ns = self.ns - duration.ns as i128;
        if ns >= -((LIMIT / 2) as i128) { Some(SystemTime { ns }) } else { None }
    }
}

impl Add<Duration> for SystemTime {
    type Output = SystemTime;
    fn add(self, dur: Duration) -> SystemTime {
        self.checked_add(dur).expect("overflow when adding duration to `SystemTime`")
    }
}

impl AddAssign<Duration> for SystemTime {
    fn add_assign(&mut self, other: Duration) {
        *self = *self + other;
    }
}

impl Sub<Duration> for SystemTime {
    type Output = SystemTime;
    fn sub(self, dur: Duration) -> SystemTime {
        self.checked_sub(dur).expect("overflow when subtracting duration from `SystemTime`")
    }
}

impl SubAssign<Duration> for SystemTime {
    fn sub_assign(&mut self, other: Duration) {
        *self = *self - other;
    }
}

impl fmt::Debug for SystemTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let second = 1_000_000_000;
        f.debug_struct("SystemTime").field("tv_sec", &self.ns.div_euclid(second)).field("tv_nsec", &self.ns.rem_euclid(second)).finish()
    }
}

#[derive(Clone, Debug)]
pub struct SystemTimeError(Duration);

impl SystemTimeError {
    pub fn duration(&self) -> Duration {
        self.0
    }
}

impl fmt::Display for SystemTimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "second time provided was later than self")
    }
}

impl std::error::Error for SystemTimeError {}
