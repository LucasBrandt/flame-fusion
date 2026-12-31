// Of a number whose type nobody knows yet, rustc sees the methods of traits only, not what every number can do by itself.
trait Own: Sized { fn ilog(self) -> usize; fn pow(self, n: u32) -> String; fn count_ones(self) -> &'static str; }
impl Own for usize { fn ilog(self) -> usize { 1000 + self } fn pow(self, n: u32) -> String { format!("own usize {} {}", self, n) } fn count_ones(self) -> &'static str { "usize" } }
impl Own for i32 { fn ilog(self) -> usize { 2000 + self as usize } fn pow(self, n: u32) -> String { format!("own i32 {} {}", self, n) } fn count_ones(self) -> &'static str { "i32" } }
trait Half { fn sqrt(self) -> f64; }
impl Half for f64 { fn sqrt(self) -> f64 { self / 2.0 } }
trait Wide { fn leading_zeros(self) -> String; }
impl<T: Copy + std::fmt::Debug> Wide for T { fn leading_zeros(self) -> String { format!("wide {:?}", self) } }
trait Lent { fn trailing_zeros(&self) -> i64; fn abs(&self) -> &'static str; }
impl Lent for i64 { fn trailing_zeros(&self) -> i64 { -*self } fn abs(&self) -> &'static str { "lent" } }
trait Unrelated { fn swap_bytes(self) -> u8; }
impl Unrelated for String { fn swap_bytes(self) -> u8 { self.len() as u8 } }
fn takes(x: usize) -> usize { x }
fn main() {
    let a = 1 << 3;
    println!("{}", a.ilog());
    println!("{}", 2.pow(3));
    println!("{}", 7.count_ones());
    let known: i32 = 7;
    println!("{} {}", known.pow(2), known.count_ones());
    println!("{}", 9.0.sqrt());
    println!("{} {} {}", 16f64.sqrt(), 2.25_f64.sqrt(), 1e4f64.sqrt());
    let f: f64 = 9.0;
    println!("{}", f.sqrt());
    let later = 4;
    println!("{}", later.pow(2));
    println!("{}", takes(later));
    println!("{} {}", 5.leading_zeros(), 5u8.leading_zeros());
    let lent = 12;
    println!("{} {}", lent.trailing_zeros(), lent.abs());
    println!("{} {}", 12i64.trailing_zeros(), (-12i64).abs());
    println!("{} {}", "abc".to_string().swap_bytes(), 1u16.swap_bytes());
    println!("{:?} {}", 3.max(4), 3.clone());
    let mut size = 1 << 6;
    size = size.min(1 << 5);
    println!("{}", size.ilog() - 1);
    println!("{}", vec![0u8; 100][size]);
}
