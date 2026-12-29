trait Bar<T> { fn bar(&self) -> String { format!("{}", std::any::type_name::<T>()) } fn put(&self, t: T) -> i32; }
struct S; impl Bar<i32> for S { fn put(&self, t: i32) -> i32 { t } } impl Bar<bool> for S { fn put(&self, t: bool) -> i32 { t as i32 + 100 } fn bar(&self) -> String { "own".into() } }
struct R; impl Bar<i32> for R { fn put(&self, t: i32) -> i32 { -t } }
fn a(x: &dyn Bar<i32>) { println!("{} {}", x.bar(), x.put(5)); }
fn b(x: &dyn Bar<bool>) { println!("{} {}", x.bar(), x.put(true)); }
fn main() { a(&S); b(&S); a(&R); let v: Vec<Box<dyn Bar<i32>>> = vec![Box::new(S), Box::new(R)]; for x in &v { a(&**x); } }
