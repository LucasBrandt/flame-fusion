// Formatting through helpers, generics and trait objects; numbers behind a user's own trait.
use std::fmt::{self, Display, Debug, Formatter, Write};
use std::collections::*;
use std::ops::*;
struct Table(Vec<Vec<String>>);
impl Display for Table { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { let w = f.width().unwrap_or(3); for (i, r) in self.0.iter().enumerate() { if i > 0 { writeln!(f)?; } for c in r { write!(f, "|{c:^w$}")?; } f.write_char('|')?; } Ok(()) } }
struct W<T>(T);
impl<T: Display> Display for W<T> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { f.write_str("<")?; self.0.fmt(f)?; f.write_str(">") } }
impl<T: Debug> Debug for W<T> { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { helper(&self.0, f) } }
fn helper(x: &dyn Debug, f: &mut Formatter<'_>) -> fmt::Result { f.debug_tuple("W").field(x).finish() }
trait Num: Copy + Add<Output = Self> + Mul<Output = Self> + PartialOrd + Default + Display + From<u8> { const ONE: Self; fn sq(self) -> Self { self * self } }
impl Num for i32 { const ONE: i32 = 1; } impl Num for f64 { const ONE: f64 = 1.0; } impl Num for u128 { const ONE: u128 = 1; } 
fn poly<T: Num>(x: T, n: usize) -> T { let mut r = T::ONE; for _ in 0..n { r = r * x + T::ONE; } r.sq() + T::from(3) }
fn join<I>(it: I, sep: &str) -> String where I: IntoIterator, I::Item: Display { let mut s = String::new(); for (i, x) in it.into_iter().enumerate() { if i > 0 { s += sep; } write!(s, "{x}").unwrap(); } s }
fn emit(w: &mut dyn Write, n: i32) -> fmt::Result { write!(w, "[{n:+}]") }
fn emit2<X: Write>(w: &mut X, n: i32) -> fmt::Result { emit(w, n)?; w.write_str(";") }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)] #[repr(u8)] enum Op { Add = b'+', Sub = b'-' }
impl TryFrom<char> for Op { type Error = String; fn try_from(c: char) -> Result<Self, String> { match c { '+' => Ok(Op::Add), '-' => Ok(Op::Sub), _ => Err(format!("bad {c:?}")) } } }
#[derive(Debug)] enum E { P(std::num::ParseIntError), F(fmt::Error), S { s: String } }
impl Display for E { fn fmt(&self, f: &mut Formatter) -> fmt::Result { match self { E::P(e) => write!(f, "p: {e}"), E::F(e) => Display::fmt(e, f), E::S { s } => f.write_fmt(format_args!("s={s}")) } } }
impl std::error::Error for E { fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { match self { E::P(e) => Some(e), _ => None } } }
fn main() {
    println!("{:5}\n{}", Table(vec![vec!["a".into(), "bc".into()], vec!["d".into()]]), Table(vec![]));
    println!("{:>4} {:.1} {:?} {:#?}", W(5), W(2.55), W("x"), W(vec![W(1)]));
    println!("{} {} {}", poly(2i32, 3), poly(0.5, 2), poly(10u128, 15));
    println!("{} {}", join(vec![1, 2, 3], "-"), join("abc".chars(), "/"));
    println!("{:?}", { let mut s = String::new(); emit2(&mut s, 4).unwrap(); emit(&mut s, -4).unwrap(); s });
    println!("{:?} {:?} {}", Op::try_from('+'), Op::try_from('*'), Op::Sub as u8 as char);
    println!("{:?}", "1+2".chars().map(|c| Op::try_from(c).ok()).collect::<Vec<_>>());
    println!("{} | {} | {}", E::P("".parse::<i32>().unwrap_err()), E::F(fmt::Error), E::S { s: "q".into() });
    println!("{:?}", std::error::Error::source(&E::P("x".parse::<i32>().unwrap_err())).map(|e| e.to_string()));
    println!("{:?}", b"a1 b2".iter().filter(|b| b.is_ascii_digit()).map(|b| b - b'0').collect::<Vec<u8>>());
    println!("{:?}", "a1".bytes().all(|b| u8::is_ascii_alphanumeric(&b)));
    println!("{:?}", { let mut h: HashMap<char, usize> = HashMap::new(); for c in "hello".chars() { *h.entry(c).or_default() += 1; } let mut v: Vec<_> = h.into_iter().collect(); v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); v });
    println!("{}", (1..=3).map(|i| "*".repeat(i)).collect::<Vec<_>>().join("\n"));
    println!("{}", format!("{:>w$}{:<w$}|", "ab", 'c', w = 2 + 2));
    println!("{:?}", { let x: Box<dyn Fn(f64) -> f64> = Box::new(f64::sqrt); x(16.0) });
    println!("{:?}", [f64::sin, f64::cos].iter().map(|f| f(0.0)).collect::<Vec<_>>());
    println!("{:?}", { let f: fn(&str) -> String = str::to_uppercase; f("ab") });
    println!("{:?}", vec!["a", "b"].iter().map(ToString::to_string).collect::<Vec<_>>());
    println!("{:?}", ["b", "a"].iter().copied().map(str::len).sum::<usize>());
    println!("{:?}", { let mut a = [3u8, 1, 2]; a.sort_by_key(|x| std::cmp::Reverse(*x)); a });
    println!("{:?}", { let mut x = 5i32; x <<= 2; x ^= 3; x |= 64; x &= !1; x %= 50; x >>= 1; x });
    println!("{:?}", { let mut x = 1u8; let y = &mut x; *y += 1; *y <<= 3; x });
    println!("{:?}", { let mut v = vec![1.5f32]; v[0] += 1.0; v[0] *= 2.0; v[0] %= 4.0; v });
    println!("{:?}", (i16::from_be_bytes([0xff, 0xfe]), u32::from_ne_bytes([1, 0, 0, 0]), 1.0f32.to_bits(), f64::from_bits(0x3ff8000000000000)));
    println!("{:?}", { let [a, b] = 0x1234u16.to_be_bytes(); (a, b) });
    println!("{:?}", { let s = "αβγ"; (&s[2..4], s.chars().rev().collect::<String>(), s.char_indices().map(|(i, _)| i).collect::<Vec<_>>()) });
    println!("{:?}", { let mut it = "a b c".split_whitespace(); it.next(); it.collect::<Vec<_>>() });
    println!("{:?}", { let s = String::from("x,y"); let (a, b) = s.split_once(',').unwrap(); [a, b].concat() });
    println!("{:?}", { let mut s = "abc".to_string(); let c = s.pop().unwrap(); s.insert(0, c); s.extend(['z'; 2]); s });
    println!("{:?}", { let c = 'x'; match c { 'a'..='m' => 1, 'n'..='z' => 2, _ => 3 } });
    println!("{:?}", { let n = 300u16; match n { 0..=255 => "small", 256.. => "big" } });
    println!("{:?}", { let t: (u8, i64) = (255, i64::from(255u8) + 1); t.0 as i64 + t.1 });
    println!("{:?}", (0u8..=255).rev().step_by(100).collect::<Vec<_>>());
    println!("{:?}", u64::pow(2, 10) + 2u64.pow(3) + i32::abs(-4) as u64 + u64::max(3, 4));
    println!("{:?}", (f64::MAX + f64::MAX, -1.0f64 / 0.0, (0.0f64 / 0.0).is_nan(), 1e308 * 10.0 == f64::INFINITY));
    println!("{:?}", [1.0f32, 2.0].iter().product::<f32>() / [1.0f32, 2.0].len() as f32);
    println!("{:e} {:?} {}", 1234.5f32, 1.0e-10f32, 1.0e15f32);
    println!("{:10.3e}|{:<+12.1e}|{:#?}", 1234.5, -0.00012, 1.0);
    println!("{}", i64::MIN);
    println!("{:?}", "9223372036854775808".parse::<i64>().is_err() && "-9223372036854775808".parse::<i64>().is_ok());
    println!("{:#018b} {:#06X} {:o}", 0b1011, 0xAB, 0o17);
    println!("{:?}", format!("{:?}", 'a'..'c') + &format!("{:?}", Some("é\u{200b}")));
    println!("{:?}", 'a' as u32 + ('b' as u8 - b'a') as u32);
    println!("{:?}", ('a'..'d').zip(1..).map(|(c, n)| format!("{c}{n}")).collect::<Vec<_>>().concat());
    println!("{:?}", { let mut buf = [0u8; 4]; let s = 'é'.encode_utf8(&mut buf); (s.len(), s.to_string(), buf) });
}
