// Methods of the program's own traits on numbers whose type only shows later.
mod q2 {
trait Name { fn name(&self) -> String; }
impl Name for i32 { fn name(&self) -> String { "i32".into() } } impl Name for u8 { fn name(&self) -> String { "u8".into() } } impl Name for i64 { fn name(&self) -> String { "i64".into() } }
impl Name for f32 { fn name(&self) -> String { "f32".into() } } impl Name for f64 { fn name(&self) -> String { "f64".into() } }
impl<T: Name> Name for Vec<T> { fn name(&self) -> String { format!("Vec<{}>", self.first().map(|x| x.name()).unwrap_or_default()) } }
fn take(_: u8) {} fn g<T: Name>(t: T) -> String { t.name() }
pub fn main() {
    let y = 5; println!("{}", g(y)); take(y);
    let z = 5; let s = (&z).name(); let v: Vec<i64> = vec![z]; println!("{} {:?}", s, v);
    let q = 1.5; println!("{}", q.name()); let _w: f32 = q;
    let arr = [1, 2, 3]; println!("{}", arr[0].name()); let _: [u8; 3] = arr;
    let mut vv = Vec::new(); vv.push(1); println!("{}", vv.name()); let _: Vec<u8> = vv;
    println!("{}", 5.name());
    let mut acc = 0; for i in 0..2 { println!("{}", i.name()); acc += i; } let _b: u8 = acc;
    let c = |a| { let r = g(a); r }; println!("{}", c(7)); take(3);
    let m = if acc > 3 { 1 } else { 2 }; println!("{}", m.name()); let _t: (u8, i64) = (acc, m);
}
}

mod q3 {
trait Only { fn only(&self) -> String; } impl Only for u16 { fn only(&self) -> String { format!("u16 {}", self) } }
fn o<T: Only>(t: T) -> String { t.only() }
pub fn main() { println!("{}", o(5)); println!("{}", 5.only()); }
}

mod q4 {
trait Name { type Out: std::fmt::Debug; const K: u32; fn name(&self) -> String; fn wrap(self) -> Self::Out; fn twice(self) -> Self; fn mk() -> Self where Self: Sized; fn dflt(&self) -> String { format!("d{}", self.name()) } }
impl Name for i32 { type Out = Option<i32>; const K: u32 = 32; fn name(&self) -> String { "i32".into() } fn wrap(self) -> Option<i32> { Some(self) } fn twice(self) -> i32 { self.wrapping_mul(2) } fn mk() -> i32 { 1 } }
impl Name for u8 { type Out = (u8, u8); const K: u32 = 8; fn name(&self) -> String { "u8".into() } fn wrap(self) -> (u8, u8) { (self, self) } fn twice(self) -> u8 { self.wrapping_mul(2) } fn mk() -> u8 { 2 } }
trait Conv<T> { fn conv(self) -> T; } impl Conv<String> for i32 { fn conv(self) -> String { "is".into() } } impl Conv<bool> for i32 { fn conv(self) -> bool { self > 0 } } impl Conv<String> for u8 { fn conv(self) -> String { "us".into() } }
trait Blk { fn blk(&self) -> usize; } impl<T: Name> Blk for T { fn blk(&self) -> usize { std::mem::size_of::<T>() } }
fn take(_: u8) {}
pub fn main() {
    let x = 5; println!("{} {}", Name::name(&x), x.dflt()); println!("{:?}", x.wrap()); println!("{}", x.blk()); take(x);
    let y = 200; let z = y.twice(); println!("{}", z); take(z);
    println!("{:?} {}", 5.wrap(), 200.twice());
    let s: bool = 5.conv(); let t: String = 5.conv(); println!("{} {}", s, t); let u = 7; let w: String = u.conv(); take(u); println!("{}", w);
    let m = Name::mk(); take(m); println!("{}", m);
    let v = [1, 2, 3]; for i in v.iter() { print!("{} ", i.name()); } take(v[0]); for i in v { print!("{} ", i.twice()); } println!();
    let f = |a| Name::twice(a); println!("{}", f(150)); 
    let r: Vec<u8> = (100..103).map(|i| i.twice()).collect(); println!("{:?}", r);
    let mut sum = 0; for i in 1..=3 { sum += i.twice(); } println!("{}", sum);
    println!("{}", (1 + 2).name()); println!("{}", (-1).name());
}
}

fn main() {
    q2::main();
    q3::main();
    q4::main();
}
