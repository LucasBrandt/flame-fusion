trait Bar<T> { fn put(&self, t: T) -> i32; }
trait Both: Bar<i32> + Bar<bool> {}
struct S; impl Bar<i32> for S { fn put(&self, t: i32) -> i32 { t } } impl Bar<bool> for S { fn put(&self, t: bool) -> i32 { t as i32 + 100 } }
impl Both for S {}
fn a(x: &dyn Both) { println!("{} {}", x.put(5), x.put(true)); let y: &dyn Bar<bool> = x; println!("{}", y.put(false)); }
fn g<T: Both + ?Sized>(x: &T) { println!("{} {}", x.put(5), x.put(true)); }
fn main() { a(&S); g(&S); g(&S as &dyn Both); }
