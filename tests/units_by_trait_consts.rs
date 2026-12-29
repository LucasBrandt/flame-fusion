mod sealed { pub trait Mo<T, O> { const VALUE: O; } pub trait Df<T> { type Output; } } use sealed::*;
#[derive(Clone, Copy)] pub struct Sec<const N: u128 = 1>; #[derive(Clone, Copy)] pub struct Min<const N: u128 = 1>; #[derive(Clone, Copy)] pub struct Day<const N: u128 = 1>;
const fn mv<T, U, O>(_: T) -> O where T: Mo<U, O> + Copy { T::VALUE }
macro_rules! im { ($($t:ident per { $($l:ident : [$d:ty] $($o:ty)|+ = $v:expr; $($fo:ty)|+ = $f:expr;)+ })*) => { $( impl $t<1> { pub const fn per<T>(_larger: T) -> <T as Df<Self>>::Output where T: Mo<Self, T::Output> + Df<Self> + Copy { T::VALUE } pub const fn per_t<Output>(larger: impl Mo<Self, Output> + Copy) -> Output { mv(larger) } }
 $( $(impl Mo<$t, $o> for $l { const VALUE: $o = $v; })+ $(impl Mo<$t, $fo> for $l { const VALUE: $fo = $f; })+ impl Df<$t> for $l { type Output = $d; } )+ )* } }
im! { Sec per { Min: [u8] u8|u16|u32|i32|i64 = 60; f32|f64 = 60.; Day: [u32] u32|i32|i64 = 86_400; f32|f64 = 86_400.; } Min per { Day: [u16] u16|i64 = 1440; f64 = 1440.; } }
struct Du { s: i64 } impl Du { const fn days(d: i64) -> Du { Du { s: d * Sec::per_t::<i64>(Day) } } const DAY: Du = Du::days(1); fn f(&self) -> f64 { self.s as f64 / Sec::per_t::<f64>(Min) } }
const T: [u8; Sec::per(Min) as usize / 20] = [1; 3];
fn main() { println!("{} {}", Du::days(2).s, Du::DAY.s); println!("{} {} {}", Sec::per(Min), Min::per(Day), Sec::per(Day)); println!("{} {}", Du::days(1).f(), T.len()); let x: i32 = Sec::per_t(Day); println!("{x}"); }
