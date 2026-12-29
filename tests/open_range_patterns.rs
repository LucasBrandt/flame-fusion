macro_rules! version { ($range:expr) => { $crate::hint_of(::core::ops::RangeBounds::contains(&$range, &VERSION)) } } pub fn hint_of(b: bool) -> bool { b }
macro_rules! v2 { ($r:expr) => { ($r).contains(&2) } } macro_rules! v3 { ($r:expr) => { ::std::ops::RangeBounds::<u8>::contains(&$r, &VERSION) } }
fn f<const VERSION: u8>() -> i32 { if version!(3..) { 1 } else if version!(..=1) { 2 } else { 3 } }
fn main() { more(); println!("{} {} {}", f::<1>(), f::<2>(), f::<4>()); if v2!(3..) { println!("a"); } if v2!(..=2) { println!("b"); } const VERSION: u8 = 2; if v3!(1..3) { println!("c"); } match 5 { x if v2!(x..) => println!("d"), _ => println!("e") } }
macro_rules! ver { ($pat:pat) => { const { matches!(VERSION, $pat) } } } macro_rules! mp { ($e:expr, $p:pat) => { match $e { $p => 1, _ => 0 } }; ($e:expr, $p:pat, $q:pat) => { match $e { $p | $q => 2, _ => 0 } } } macro_rules! mi { ($e:expr, $p:pat) => { if let $p = $e { 1 } else { 0 } } }
fn g<const VERSION: u8>() -> i32 { if ver!(3..) { 1 } else if ver!(0..=1) { 2 } else { 3 } }
pub fn more() { println!("{} {} {}", g::<1>(), g::<2>(), g::<4>()); println!("{} {} {} {}", mp!(4, 3..), mp!(4, 0..3), mp!(4, 1..=2, 4..), mi!(7, 5..)); println!("{}", matches!(9, 3..)); println!("{}", matches!((1, 9), (0.., 3..) if true)); }
