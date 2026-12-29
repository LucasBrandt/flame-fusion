// lexing
macro_rules! t { ($($x:tt)*) => { println!("{:?}", [$(stringify!($x)),*]); } }
macro_rules! lf { ($x:lifetime) => { println!("{}", stringify!($x)); } }
struct S(((i32, i32), i32), i32);
struct X<'r#fn>(&'r#fn i32);
mod r#mod { pub fn r#fn() -> i32 { 4 } }
fn main() {
    println!("{:?}", "a\
    　b \

       c\
 d");
    println!("{:?}", "tab\
\tx");
    let s = S(((1, 2), 3), 4); println!("{} {} {} {}", s.0.0.1, s.0 .1, s.0.1, (s.0.0).0);
    println!("{} {} {} {} {} {}", 1_000., 1e3, 1.5E-3, 2_f32, 0xE+1, 1_0e+1_0);
    println!("{} {} {} {}", 0b1111_0000u8, 0o17, 0xffi64, 1__0u8);
    println!("{:?} {:?} {:?} {:?}", 'a', '\'', '"', '\u{1F600}'); println!("{:?} {:?} {:?}", b'\'', b'"', b'\\');
    println!("{:?} {:?} {:?}", b"\xff\0a\"", br#"a"\"#, "\x7f\u{0_0_e9}"); println!("{:?} {:?}", c"a\xffé", cr"\n");
    t!(1.0 1. 1.e 1..2 1.foo 1e5 0x1F 1u8 1.0f32 'a 'a' '\n' b'a' "s" r"s" r##"a"#"## b"x" c"y" a+=b a||b a&&b ..= ... .. => -> :: # ! ? ~ @);
    t!(a.0.1 a.0 .1 r#fn r#abc r#type _ __ _a 'static '_ <<= >>= >> >= > = ==);
    lf!('a); lf!('r#fn); lf!('static); let x = 5; println!("{}", X(&x).0); println!("{}", r#mod::r#fn());
    let é = 1; println!("{}", é + 1); let 名前 = 2; println!("{名前}");
    println!("{}", 1.max(2)); println!("{:?}", (1..2, 1..=2, ..3)); println!("{}", 5 - -3 - - 2); println!("{}", !!true); let v = &&&5; println!("{}", ***v); println!("{}", 7 & &3); let a = 6; println!("{} {}", a<<1, a>>1);
    let r = |x: i32| -> i32 { x }; println!("{}", r(1)); let o = || 5; println!("{}", o()); println!("{}", 'l: { break 'l 5 }); println!("{}", b'l' as u8);
    println!("{}", "日本\u{8a9e}".len()); println!("{} {}", line!(), column!()); let _ = "日本"; println!("{}", { let _ = "日本"; column!() });
    println!("{}", 340282366920938463463374607431768211455u128); println!("{}", 0xffff_ffff_ffff_ffff_ffff_ffff_ffff_ffffu128); println!("{}", -170141183460469231731687303715884105728i128); println!("{:?}", 0.1f32 as f64); println!("{}", 1e-7); println!("{:?}", 123456789012345680.0f64); println!("{:?}", 5e-324); println!("{:?}", 1.7976931348623157e308); println!("{}", 16777217f32); println!("{}", 0.1f32 + 0.2f32);
}
