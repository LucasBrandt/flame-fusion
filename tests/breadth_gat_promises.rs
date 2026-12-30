use std::hash::{Hash, Hasher};
trait Size { type Of<T>: AsRef<[T]> + AsMut<[T]> + IntoIterator<Item = T> + std::borrow::Borrow<[T]>; const N: usize; }
struct U3; impl Size for U3 { type Of<T> = [T; 3]; const N: usize = 3; }
struct Arr<T, U: Size>(U::Of<T>);
impl<T: Hash, U: Size> Hash for Arr<T, U> { fn hash<H: Hasher>(&self, s: &mut H) { self.0.as_ref().hash(s) } }
impl<T: Copy + std::ops::Add<Output = T>, U: Size> Arr<T, U> {
    fn first(&self) -> T { let s = self.0.as_ref(); s[0] }
    fn sum(self) -> T { let mut it = self.0.into_iter(); let a = it.next().unwrap(); it.fold(a, |a, b| a + b) }
    fn set(&mut self, x: T) { self.0.as_mut()[1] = x; let b: &[T] = std::borrow::Borrow::borrow(&self.0); assert_eq!(b.len(), U::N); }
}
fn main() { let mut a = Arr::<u8, U3>([1, 2, 3]); let mut h = std::hash::DefaultHasher::new(); a.hash(&mut h); println!("{:x}", h.finish()); a.set(9); println!("{} {}", a.first(), a.sum()); }
