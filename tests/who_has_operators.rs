// Which of std's types have which operators, as methods and as bounds.
use std::{borrow::Cow, collections::*, num::*, ops::*, time::*, rc::Rc, cell::Cell};
trait Has { fn neg(&self) -> u8 { 9 } fn not(&self) -> u8 { 8 } fn bitor(&self, x: i32) -> u8 { 7 } fn shl(&self, x: i32) -> u8 { 6 } fn rem(&self, x: i32) -> u8 { 5 } fn mul(&self, x: i32) -> u8 { 4 } }
impl Has for Cow<'static, str> {} impl Has for NonZero<u8> {} impl Has for Wrapping<u8> {} impl Has for Duration {} impl Has for Instant {} impl Has for std::cmp::Ordering {} impl Has for Rc<i32> {} impl Has for Cell<i32> {} impl Has for HashSet<i32> {} impl Has for std::cmp::Reverse<i32> {} impl Has for fn(i32) -> i32 {} impl Has for u16 {} impl Has for std::net::Ipv4Addr {}
fn f(x: i32) -> i32 { x } struct Q<T>(T); impl<T: Neg<Output = T>> Neg for Q<T> { type Output = Q<T>; fn neg(self) -> Q<T> { Q(-self.0) } } impl<T: Copy> Has for Q<T> { fn neg(&self) -> u8 { 3 } }
struct Probe<T>(T); trait Yes { fn say(&self) -> &str { "yes" } } trait No { fn say(&self) -> &str { "no" } } 
impl<T: Neg> Yes for &Probe<T> {} impl<T> No for Probe<T> {}
macro_rules! asks { ($($x:expr),*) => { $(print!("{} ", (&&Probe($x)).say());)* println!(); } }
fn main() { let c: Cow<'static, str> = "x".into(); println!("{} {} {} {}", c.neg(), c.not(), c.shl(1), c.rem(1)); let z = NonZero::new(5u8).unwrap(); println!("{} {} {}", z.neg(), Has::not(&z), z.mul(1));
 let w = Wrapping(3u8); println!("{} {} {}", w.neg(), w.not(), w.shl(1)); let d = Duration::from_secs(1); println!("{} {} {:?} {}", d.neg(), d.rem(1), d.mul(3), d.shl(1)); let i = Instant::now(); println!("{} {}", i.neg(), i.mul(1));
 let o = std::cmp::Ordering::Less; println!("{} {}", o.neg(), o.not()); let r = Rc::new(5); println!("{} {} {}", r.neg(), r.not(), r.mul(1)); let e = Cell::new(1); println!("{} {}", e.neg(), e.shl(1)); let h = HashSet::from([1]); println!("{} {} {}", h.neg(), h.mul(1), h.shl(1));
 println!("{} {}", std::cmp::Reverse(1).neg(), std::cmp::Reverse(1).not()); let g: fn(i32) -> i32 = f; println!("{} {}", g.neg(), g.not()); println!("{} {}", 7u16.neg(), 7u16.mul(3)); println!("{} {}", Q("a").neg(), Neg::neg(Q(4)).0);
 asks!(1i32, 1u32, 1.5, true, "s", 'c', String::new(), Some(1), Rc::new(1), &1i32, &1u32, Q(1), Q('c'), Wrapping(1u8), Saturating(1u8), Saturating(1i8), NonZero::new(1i8).unwrap(), NonZero::new(1u8).unwrap(), Duration::ZERO, (1, 2), [1], vec![1], (), Box::new(1), f); }
