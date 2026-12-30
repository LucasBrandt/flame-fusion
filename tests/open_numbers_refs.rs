macro_rules! t { ($m:ident $($t:ty = $n:literal),*) => { mod $m { pub trait K { fn k(&self) -> &'static str; } $(impl K for $t { fn k(&self) -> &'static str { $n } })* pub trait O { fn o(self) -> &'static str; } $(impl O for $t { fn o(self) -> &'static str { $n } })* } } }
t!(a i64 = "i64", &i64 = "&i64"); t!(b i32 = "i32", &i32 = "&i32"); t!(c u8 = "u8", &i32 = "&i32"); t!(d f32 = "f32", &f64 = "&f64"); t!(f u8 = "u8", u16 = "u16", &u8 = "&u8");
fn main() {
    use a::*; println!("{} {} {} {}", 5.k(), (&5).k(), 5.o(), (&5).o()); let x = &5; println!("{} {}", x.k(), (&x).k());
    use b::*; println!("{} {} {} {}", 5.k(), (&5).k(), 5.o(), (&5).o()); let x = &5; println!("{} {}", x.k(), (&x).k());
    use c::*; println!("{} {}", 5.k(), 5.o()); println!("{}", (&5).o());
    use d::*; println!("{} {}", 5.0.k(), 5.0.o()); println!("{}", (&5.0).o());
    use f::*; let x = 5; println!("{} {}", x.k(), (&x).k()); let _: u16 = x;
    use f::*; let x = 5; println!("{} {}", (&x).k(), x.o()); let _: u8 = x;
}
