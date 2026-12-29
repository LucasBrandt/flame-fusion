// AssertUnwindSafe has impls of its own, next to those of what is in it.
use std::panic::AssertUnwindSafe;
trait Nm { fn nm(&self) -> String; fn go(self) -> String where Self: Sized { format!("go {}", self.nm()) } }
impl Nm for i32 { fn nm(&self) -> String { "i32".into() } }
impl<T: Nm> Nm for Vec<T> { fn nm(&self) -> String { format!("vec {}", self.len()) } }
impl<T: Nm> Nm for AssertUnwindSafe<T> { fn nm(&self) -> String { format!("safe {}", self.0.nm()) } }
struct W<T>(T); impl<T: Nm> Nm for W<T> { fn nm(&self) -> String { format!("w {}", self.0.nm()) } }
fn show<T: Nm>(t: T) -> String { t.nm() }
fn dy(t: &dyn Nm) -> String { t.nm() }
fn main() {
    let a = AssertUnwindSafe(3); println!("{} {} {}", a.nm(), show(AssertUnwindSafe(4)), show(4));
    println!("{} {}", show(W(AssertUnwindSafe(1))), show(AssertUnwindSafe(W(1))));
    println!("{} {}", dy(&AssertUnwindSafe(1)), dy(&1));
    println!("{} {}", AssertUnwindSafe(vec![1, 2]).go(), vec![AssertUnwindSafe(1)][0].nm());
    println!("{}", AssertUnwindSafe(AssertUnwindSafe(1)).nm());
    let b: Box<dyn Nm> = Box::new(AssertUnwindSafe(7)); println!("{} {}", b.nm(), Some(AssertUnwindSafe(1)).map(|x| x.nm()).unwrap());
}
