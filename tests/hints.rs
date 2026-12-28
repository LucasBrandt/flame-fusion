use std::hint; const LO: i32 = -3; const HI: i32 = 9;
struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn f(x: i32) -> &'static str { match x { i32::MIN..LO => "low", LO..=0 => "neg", n @ 1..HI if n % 2 == 1 => "odd", 1..=HI => { hint::cold_path(); "mid" } i32::MAX => "max", _ => "hi" } }
fn g(c: char) -> bool { matches!(c, 'a'..='f' | '0'..='9') }
fn main() { for x in [-9, -3, 0, 3, 4, 9, 10, i32::MAX] { println!("{} {}", x, f(x)); } let a = hint::select_unpredictable(f(3) == "odd", D(1), D(2)); println!("got {}", a.0); println!("{} {}", g('c'), g('z'));
 let n: Option<u8> = Some(3); let v = match n { Some(v) => v, None => unsafe { hint::unreachable_unchecked() } }; println!("{v}"); hint::spin_loop(); unsafe { hint::assert_unchecked(v == 3) }; println!("{}", hint::black_box(v)); }
