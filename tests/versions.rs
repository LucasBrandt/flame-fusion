use std::cell::Cell;
struct Lazy<T>(Cell<Option<T>>);
impl<T: Copy> Lazy<T> {
    fn get<F: FnOnce() -> T>(&self, f: F) -> T { if self.0.get().is_none() { self.0.set(Some(f())); } self.0.get().unwrap() }
}
struct Kind<T>(T);
impl Kind<i32> { fn name(&self) -> String { format!("int {}", self.0) } fn make() -> Self { Kind(1) } }
impl Kind<bool> { fn name(&self) -> String { format!("bool {}", !self.0) } fn make() -> Self { Kind(false) } }
struct Meters(u32);
impl std::ops::DivAssign<Meters> for u32 { fn div_assign(&mut self, m: Meters) { *self = *self / m.0 + 1000; } }
fn main() {
    let a = Lazy(Cell::new(None)); let b = Lazy(Cell::new(None));
    println!("{} {}", a.get(|| 5u8) + 1, b.get(|| "x"));
    println!("{} {}", Kind(3).name(), Kind(true).name());
    println!("{} {}", Kind::<i32>::make().name(), Kind::<bool>::make().name());
    let mut n = 100u32; n /= 10; n /= Meters(5);
    println!("{}", n);
}
