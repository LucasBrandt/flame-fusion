// An array type that is made by way of itself with a MaybeUninit around every item, as in hybrid-array.
use std::cell::{Cell, UnsafeCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::mem::MaybeUninit;
struct Arr<T, const N: usize>([T; N]);
impl<T, const N: usize> Arr<T, N> {
    fn from_fn(f: impl Fn(usize) -> T) -> Self {
        let mut a = Arr::<MaybeUninit<T>, N>::uninit();
        for i in 0..N {
            a.0[i].write(f(i));
        }
        unsafe { a.assume_init() }
    }
}
impl<T, const N: usize> Arr<MaybeUninit<T>, N> {
    fn uninit() -> Self { Self(unsafe { MaybeUninit::uninit().assume_init() }) }
    unsafe fn assume_init(self) -> Arr<T, N> { Arr(self.0.map(|x| unsafe { x.assume_init() })) }
}
impl<T: Clone, const N: usize> Clone for Arr<T, N> { fn clone(&self) -> Self { Self::from_fn(|i| self.0[i].clone()) } }
impl<T: Hash, const N: usize> Hash for Arr<T, N> { fn hash<H: Hasher>(&self, h: &mut H) { self.0.hash(h) } }
impl<T: PartialEq, const N: usize> PartialEq for Arr<T, N> { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
// Which of std's types can be told apart, hashed and copied decides which impl there is.
trait Tell { fn tell(&self) -> &'static str; }
struct Held<T>(T);
impl<T> Tell for &Held<T> { fn tell(&self) -> &'static str { "no" } }
impl<T: Hash> Tell for Held<T> { fn tell(&self) -> &'static str { "hash" } }
fn main() {
    let a = Arr::<String, 3>::from_fn(|i| format!("<{i}>"));
    let b = a.clone();
    println!("{:?} {}", b.0, a == b);
    let mut h = DefaultHasher::new();
    Arr::<u8, 2>::from_fn(|i| i as u8).hash(&mut h);
    println!("{:x}", h.finish());
    println!("{} {}", (&Held(1)).tell(), (&Held("x")).tell());
    println!("{} {}", (&Held(Cell::new(1))).tell(), (&Held(HashMap::<i32, i32>::new())).tell());
    println!("{} {}", (&Held(UnsafeCell::new(1))).tell(), (&Held(MaybeUninit::new(1))).tell());
}
