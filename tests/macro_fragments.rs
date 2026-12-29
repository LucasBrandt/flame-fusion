// What a macro has matched as an expression or a type stays one; whose `x` and `'a` is whose.
mod h1b {
macro_rules! outer { ($a:expr) => {{
    macro_rules! inner { ($e:expr) => {{ let x = 1; $e * 10 + x }} }
    let x = $a; inner!(x)
}} }
macro_rules! rec { ($acc:expr;) => { $acc }; ($acc:expr; $h:tt $($t:tt)*) => {{ let v = $acc + 1; rec!(v * 2; $($t)*) }} }
pub fn main() {
    println!("{}", outer!(5));
    println!("{}", rec!(0; a b c));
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

mod h3 {
macro_rules! lit { ($l:literal) => { $l.abs() }; }
macro_rules! ex { ($l:expr) => { $l.abs() }; }
macro_rules! lpow { ($l:literal) => { $l.pow(2) }; }
pub fn main() { println!("{} {}", lit!(-5i32), ex!(-5i32)); println!("{}", lpow!(-3i32)); }
}

mod h4 {
macro_rules! which { (1) => { "one" }; ($e:expr) => { "expr" } }
macro_rules! count { () => { 0 }; ($h:tt $($t:tt)*) => { 1 + count!($($t)*) } }
macro_rules! fwd { ($e:expr) => { which!($e) } }
macro_rules! fwl { ($e:literal) => { which!($e) } }
macro_rules! fwt { ($e:tt) => { which!($e) } }
macro_rules! wid { (foo) => { "foo" }; ($e:ident) => { "ident" } }
macro_rules! fwi { ($e:ident) => { wid!($e) } }
macro_rules! tyw { (i32) => { "vec" }; ($t:ty) => { "ty" } }
macro_rules! fty { ($t:ty) => { tyw!($t) } }
pub fn main() {
    println!("{} {} {} {}", fwd!(1), fwl!(1), fwt!(1), which!(1));
    println!("{} {}", fwd!(1 + 1), fwi!(foo));
    println!("{} {}", fty!(i32), tyw!(i32));
}
}

mod h5 {
macro_rules! which { (1) => { "one" }; ($e:expr) => { "expr" } }
macro_rules! count { () => { 0 }; ($h:tt $($t:tt)*) => { 1 + count!($($t)*) } }
macro_rules! cty { ($($t:ty),*) => { count!($($t)*) } }
macro_rules! cex { ($($t:expr),*) => { count!($($t)*) } }
macro_rules! clt { ($($t:literal),*) => { count!($($t)*) } }
macro_rules! cpt { ($($t:pat),*) => { count!($($t)*) } }
macro_rules! cpa { ($($t:path),*) => { count!($($t)*) } }
macro_rules! cst { ($($t:stmt);*) => { count!($($t)*) } }
macro_rules! cbl { ($($t:block)*) => { count!($($t)*) } }
macro_rules! cvi { ($t:vis struct) => { count!($t struct) } }
macro_rules! cit { ($($t:item)*) => { count!($($t)*) } }
macro_rules! cme { ($($t:meta),*) => { count!($($t)*) } }
pub fn main() {
    println!("{} {} {}", cty!(Vec<u8>, i32, &str), cex!(1 + 2, 3), clt!(-1, 2));
    println!("{} {}", cpt!(Some(_), 1 | 2, _), cpa!(std::mem::swap, a));
    println!("{} {}", cst!(let x = 1; f(3)), cbl!({ 1 } { 2 }));
    println!("{} {}", cit!(fn f() {} struct X;), cme!(inline(always), test));
}
}

mod h6b {
macro_rules! st { ($t:stmt) => { "stmt" }; ($($t:tt)*) => { "tts" } }
macro_rules! e24 { ($t:expr) => { "expr" }; ($($t:tt)*) => { "tts" } }
macro_rules! mm { ($($a:ident)* = $b:expr) => { "assign" }; ($($t:tt)*) => { "tts" } }
macro_rules! nest { ($($a:ident : [$($b:expr),*]);* $(;)?) => { vec![$((stringify!($a), vec![$($b),*])),*] } }
pub fn main() {
    println!("{}", st!(let Some(_x) = Some(1) else { return }));
    println!("{}", mm!(a b = 3));
    println!("{:?}", nest!(a: [1, 2]; b: []; c: [3];));
}
}

mod h7 {
macro_rules! patr { ($p:pat, $e:expr) => { match $e { &$p => "ref yes", _ => "no" } } }
pub fn main() {    println!("{} {}", patr!(1 | 2, &2), patr!(1 | 2, &3)); }
}

mod h8 {
macro_rules! pata { ($p:pat, $e:expr) => { match $e { v @ $p => v, _ => 0 } } }
macro_rules! two { ($a:pat, $b:pat, $e:expr) => { match $e { ($a, $b) => 1, _ => 0 } } }
pub fn main() {    println!("{} {}", pata!(1 | 2, 2), pata!(1 | 2, 3)); println!("{}", two!(1 | 2, Some(3) | None, (2, None))); }
}

mod h9 {
macro_rules! m { ($l:literal) => { match 3 - 8 { $l => "neg", _ => "other" } }; }
macro_rules! rng { ($l:literal, $h:literal) => { match 0i32 { $l..=$h => "in", _ => "out" } }; }
macro_rules! s { ($l:literal) => { concat!("a", $l, stringify!($l)) }; }
macro_rules! mk { ($n:ident, $v:expr) => { macro_rules! $n { ($e:expr) => {{ let v = $v; let w = 2; v * 100 + w * 10 + $e }}; } } }
macro_rules! def3 { ($($n:ident = $e:expr),*) => { $(let $n = $e;)* macro_rules! sum { () => { 0 $(+ $n)* } } } }
macro_rules! pub_struct { ($v:vis struct $n:ident { $($fv:vis $f:ident : $t:ty = $d:expr),* $(,)? }) => {
  #[derive(Debug)] $v struct $n { $($fv $f: $t),* } impl Default for $n { fn default() -> Self { $n { $($f: $d),* } } } } }
pub_struct! { pub struct P { pub a: Vec<u8> = vec![1], b: i32 = -5, } }
macro_rules! op { ($a:expr, plus, $b:expr) => { $a + $b }; ($a:expr, times, $b:expr) => { $a * $b }; }
macro_rules! through { ($a:expr, $o:ident, $b:expr) => { op!($a, $o, $b) } }
macro_rules! cb { ($m:ident, $($a:tt)*) => { $m!($($a)*) } }
macro_rules! ck { ($($p:pat => $r:expr),+ ; $e:expr) => { match $e { $($p => $r),+ } } }
pub fn main() {
    println!("{} {}", m!(-5), rng!(-3, 5));
    println!("{}", s!(-7));
    let v = 5; let w = 6;
    mk!(foo, 3); println!("{}", foo!(v + w)); println!("{}", foo!(foo!(1)));
    def3!(aa = 1, bb = 2); println!("{} {}", sum!(), aa);
    println!("{:?}", P::default());
    println!("{} {}", through!(1 + 2, times, 3 + 4), through!(1, plus, 2));
    println!("{}", cb!(op, 1 + 2, times, 3));
    println!("{}", ck!(Some(1) | Some(2) => "a", Some(_) => "b", None => "c"; Some(2)));
}
}

fn main() {
    h1b::main();
    h3::main();
    h4::main();
    h5::main();
    h6b::main();
    h7::main();
    h8::main();
    h9::main();
}
