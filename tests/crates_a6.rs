trait F: Sized { fn floor(self) -> Self; fn sqrt(self) -> i32; }
impl F for f64 { fn floor(self) -> Self { self.floor() + 100.0 } fn sqrt(self) -> i32 { 1 } }
impl F for i32 { fn floor(self) -> Self { self + 1 } fn sqrt(self) -> i32 { 1 } }
trait L { fn len(&self) -> usize; fn first(&self) -> i32; fn trim(&self) -> i32; }
impl L for Vec<i32> { fn len(&self) -> usize { 1 } fn first(&self) -> i32 { 5 } fn trim(&self) -> i32 { 6 } }
impl L for str { fn len(&self) -> usize { 1 } fn first(&self) -> i32 { 5 } fn trim(&self) -> i32 { 6 } }
fn main() { println!("{} {} {} {}", 2.5f64.floor(), F::floor(2.5f64), f64::floor(2.5), 3i32.floor()); println!("{} {}", 4f64.sqrt(), <f64 as F>::sqrt(4.0)); let v = vec![1, 2]; println!("{} {} {:?} {}", v.len(), L::len(&v), v.first(), Vec::len(&v)); println!("{} {} {}", " ab ".trim(), "abc".len(), L::trim("a")); println!("{}", v.trim()); }
