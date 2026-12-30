macro_rules! one { ($t:tt) => { println!("tt {}", stringify!($t)) }; ($($t:tt)*) => { println!("many {} {}", [$(stringify!($t)),*].len(), stringify!($($t)*)) } }
macro_rules! lit { ($l:literal) => { println!("lit {}", stringify!($l)) }; ($($t:tt)*) => { println!("not {}", stringify!($($t)*)) } }
macro_rules! same { (1u8) => { println!("1u8") }; ("a"b) => { println!("ab") }; ($t:tt) => { println!("other {}", stringify!($t)) } }
fn main() {
    one!("string"suffix); one!(1suffix); one!('c'suffix); one!(b"x"suffix); one!(1.5suffix); one!(b'x'suffix); one!(r"raw"suffix); one!(r#"raw"#suffix); one!(c"c"suffix);
    one!(0x1fsuffix); one!(1_000zz); one!(1.0f32); one!(2f32); one!(0b1u8); one!("a" b); one!(1.foo); one!("a"b"c"d);
    lit!("string"suffix); lit!(1suffix); lit!(-1suffix); lit!(1.5suffix); lit!('c'suffix);
    same!(1u8);  same!("a"b); same!("a"); same!("a"c); one!(1e5zz); one!(1.0e5zz); one!(12_i32); one!(1_); one!(1u128x);
}
