// Odds and ends of numbers, text and formatting in constants, macros and generic code.
use std::fmt;
const LIMIT: u32 = std::u32::MAX - 1;
const T: [f32; 2] = [std::f32::consts::PI, f32::MIN];
static NAMES: &[&str] = &["a", concat!("b", 1)];
const fn cube(x: u64) -> u64 { x.pow(3) }
const C: u64 = cube(5) + u8::MAX as u64;
const MASK: u16 = !0 << 4;
struct Hex<'a>(&'a [u8]);
impl fmt::LowerHex for Hex<'_> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { for b in self.0 { fmt::LowerHex::fmt(b, f)?; } Ok(()) } }
struct Bits(u8);
impl fmt::Binary for Bits { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { let v = self.0; fmt::Binary::fmt(&v, f) } }
impl fmt::Debug for Bits { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { if f.alternate() { write!(f, "Bits({:#010b})", self.0) } else { write!(f, "{:b}", self.0) } } }
struct Money(i64);
impl fmt::Display for Money { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.pad_integral(self.0 >= 0, "$", &format!("{}.{:02}", self.0.abs() / 100, self.0.abs() % 100)) } }
fn log(args: fmt::Arguments) -> String { format!("log: {}", args) }
macro_rules! lg { ($($t:tt)*) => { log(format_args!($($t)*)) } }
macro_rules! maxm { ($x:expr) => ($x); ($x:expr, $($r:expr),+) => {{ let a = $x; let b = maxm!($($r),+); if a > b { a } else { b } }}; }
fn main() {
    println!("{} {:?} {:?} {} {:#x}", LIMIT, T, NAMES, C, MASK);
    println!("{} {} {}", std::i32::MAX, std::f64::EPSILON, std::u8::MIN);
    println!("{:?} {:?} {:?}", std::char::from_u32(0x1F600), std::char::from_digit(9, 10), std::char::MAX);
    println!("{:02x} {:x}", Hex(&[1, 0xab]), Hex(b"hi"));
    println!("{:08b} {:#b} {:?} {:#?} {:?}", Bits(5), Bits(5), Bits(2), Bits(2), Some(Bits(3)));
    println!("{:>10}|{:<+10}|{:#}|{:010}|{:#010}", Money(1234), Money(5), Money(-99), Money(-1234), Money(7));
    println!("{} {}", lg!("x={} {:?}", 1, "y"), lg!("{0:>1$}", 7, 3));
    println!("{}", maxm!(3, 9, 4));
    println!("{}", i32::from_str_radix("-7f", 16).unwrap() + "0010".parse::<i32>().unwrap() + 010);
    println!("{} {}", 1__000.5_f64, 0b_1010_u8);
    println!("{:?}", ("a", 1.0f32, 'c', 2u8, (), [(); 2]));
    println!("{:?} {:?}", i64::MAX as f64 as i64, (u64::MAX as f64) as u64);
    println!("{:?}", (0.1 + 0.7) * 10.0);
    println!("{:?}", (0.1f32 + 0.7f32) * 10.0f32);
    println!("{:?}", (1..=20u64).product::<u64>());
    println!("{:?}", { let x = 255u8; (x as i8, x as i32, x as char, x as f32, (x as i8) as u32) });
    println!("{:?}", { let mut n = 27u64; let mut c = 0; while n != 1 { n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 }; c += 1; } c });
    println!("{:?}", { let s: &'static str = "x"; let t: String = s.into(); let u: Box<str> = t.clone().into_boxed_str(); (u.len(), t == *u) });
    println!("{:?}", { let v: Vec<char> = "abc".chars().collect(); let s: String = v[1..].iter().collect(); s });
    println!("{:?}", { let v = ["x".to_string(), "y".to_string()]; (v.concat(), v.join("+")) });
    println!("{:?}", { let a = "abc"; let b = &a[1..]; a.find(b).map(|i| &a[..i]) });
    println!("{:?}", "%s \\1 #{x} $& \\0".replace("$&", "\\0#{y}"));
    println!("#{{x}} {}", "#{1+1} #@a #$b");
    println!("{}", "a\\b\"c\u{1b}[0m".len());
    println!("{:?}", 'a'..='e');
    println!("{:?}", "a.b.c".rsplitn(2, '.').collect::<Vec<_>>());
    println!("{:?}", "ab".chars().flat_map(char::to_uppercase).collect::<String>());
    println!("{:?}", "ab".chars().flat_map(|c| std::iter::repeat(c).take(2)).collect::<String>());
    println!("{:?}", "x=1".parse::<f64>().unwrap_or_default());
    println!("{:?}", char::UNICODE_VERSION.0 > 10);
}
