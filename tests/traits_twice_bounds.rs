trait Bar<T> { fn put(&self, t: T) -> i32; fn name(&self) -> &'static str { "d" } }
trait Both: Bar<i32> + Bar<bool> {}
struct S; impl Bar<i32> for S { fn put(&self, t: i32) -> i32 { t } } impl Bar<bool> for S { fn put(&self, t: bool) -> i32 { t as i32 + 100 } fn name(&self) -> &'static str { "b" } }
impl Both for S {}
fn g<T: Bar<i32> + Bar<bool>>(x: &T) { println!("{} {}", x.put(5), x.put(true)); println!("{} {}", <T as Bar<i32>>::name(x), <T as Bar<bool>>::name(x)); }
fn h<T: Both>(x: &T) { println!("{} {}", x.put(5), x.put(true)); println!("{} {}", <T as Bar<i32>>::name(x), <T as Bar<bool>>::name(x)); let b = true; println!("{}", x.put(b)); }
fn main() { g(&S); h(&S); }
