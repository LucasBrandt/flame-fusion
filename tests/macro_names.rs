// What a macro's names mean where the program has used them again; repetitions that end early.
mod h1 {
macro_rules! outer { ($a:expr) => {{
    macro_rules! inner { ($e:expr) => {{ let x = 1; $e * 10 + x }} }
    let x = $a; inner!(x)
}} }
macro_rules! rec { ($acc:expr;) => { $acc }; ($acc:expr; $h:tt $($t:tt)*) => {{ let v = $acc + 1; rec!(v * 2; $($t)*) }} }
pub fn main() {
    println!("{}", outer!(5));
    println!("{}", rec!(0; a b c));
    let x = 1;
    macro_rules! getx { () => { x } }
    let x = 2;
    println!("{} {}", getx!(), x);
    { let x = 3; println!("{} {}", getx!(), x); }
    macro_rules! two { ($a:ident, $b:ident) => { let $a = 1; let $b = 2; let tmp = 7; println!("{} {} {}", $a, $b, tmp); } }
    let tmp = 9; two!(p, tmp); println!("{}", tmp);
    macro_rules! swapm { ($a:expr, $b:expr) => { let t = $a; $a = $b; $b = t; } }
    let mut t = 1; let mut u = 2; swapm!(t, u); println!("{} {}", t, u);
    macro_rules! clo { ($n:ident, $e:expr) => { |$n: i32| { let y = 100; $e + y } } }
    let y = 5; println!("{}", clo!(z, z + y)(1));
    macro_rules! lab { ($e:expr) => { 'a: loop { loop { if $e { break 'a; } break; } println!("again"); break 'a } } }
    'a: loop { lab!({ println!("in"); break 'a }); println!("no"); break; }
}
}

mod h10 {
struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("~{}", self.0); } }
pub fn main() {
    let x = 1; let mut n = 10; let s = String::from("old"); let d = D("one");
    macro_rules! get { () => { x } } macro_rules! bump { ($e:expr) => { n += $e; } } macro_rules! show { ($n:expr) => { println!("{} {} {}", s, d.0, $n) } } macro_rules! add { ($e:expr) => { x + $e } }
    let x = "two"; println!("{} {}", get!(), x); { let x = 'c'; println!("{} {}", get!(), x); let f = |x: i32| get!() * 100 + x; println!("{}", f(5)); }
    bump!(5); let n = n * 2; let s = s.len() + n; let d = D("two"); show!(s); show!(d.0); println!("{} {}", n, add!(x.len() as i32));
    for x in 5..7 { print!("{} ", get!() + x); } println!(); match Some(9) { Some(x) => println!("{}", add!(x)), None => {} }
    macro_rules! again { () => { x } } let x = 2.5; println!("{} {} {}", get!(), again!(), x); let c = move || get!() + 1; println!("{}", c()); if let Some(x) = Some(1) { println!("{}", again!().len() as i32 + x); }
}
}

mod k4 {
// NFA macros
macro_rules! opt { ($(a)? a) => { "x" }; ($($t:tt)*) => { "y" } } macro_rules! many { ($($x:ident)* ; $y:ident) => { "m" } }  macro_rules! ab { ($(a b)* a c) => { "abac" }; ($($t:tt)*) => { "no" } } macro_rules! o2 { ($(pub)? fn $n:ident) => { "fn" } } macro_rules! sepd { ($($k:ident = $v:expr),* ; $($r:tt)*) => { "sep" } } macro_rules! args { ($a:literal $(, $b:literal)* $(; last = $c:literal)?) => { concat!($a $(, $b)* $(, "L", $c)?) } }
pub fn main() { println!("{} {}", opt!(a), opt!(a a)); println!("{}", many!(a b; c)); println!("{} {} {}", ab!(a b a b a c), ab!(a c), ab!(a b a)); println!("{} {}", o2!(pub fn x), o2!(fn x)); println!("{}", sepd!(a = 1, b = 2; x y)); println!("{} {}", args!(1, 2; last = 3), args!(1)); }
}

fn written_by_a_macro() {
    let x = 0;
    macro_rules! m { ($m1:ident, $m2:ident, $x:ident) => { macro_rules! $m1 { () => { ($x, x) } } let x = 1; macro_rules! $m2 { () => { ($x, x) } } } }
    let x = 2;
    m!(m2, m3, x);
    let x = 3;
    println!("{:?} {:?} {}", m2!(), m3!(), x);
}

struct u64;
mod primitives { type u8 = u64; pub fn main() { println!("{} {}", std::mem::size_of::<u8>(), std::mem::size_of::<crate::u64>()); } }

mod editions {
macro_rules! p { ($p:pat) => { "pat" }; ($($t:tt)*) => { "tt" } } macro_rules! ex { ($e:expr) => { "e" }; ($($t:tt)*) => { "t" } }
trait T { fn m(&self, _: i32) -> i32; } struct S; impl T for S { fn m(&self, x: i32) -> i32 { x } } pub fn main() { println!("{}", p!(1)); println!("{} {}", ex!(const { 1 }), ex!(_)); let v = vec![1, 2]; let a = [1, 2]; let k: Vec<i32> = a.iter().map(|x| *x).collect(); println!("{:?}", k); let f = || { let s = S; s.m(1) }; println!("{}", f()); let x: Box<dyn T> = Box::new(S); println!("{}", x.m(4)); }
}

fn main() {
    editions::main();
    written_by_a_macro();
    primitives::main();
    h1::main();
    h10::main();
    k4::main();
}
