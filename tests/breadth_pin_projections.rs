use std::mem::ManuallyDrop; use std::pin::Pin;
struct I<T> { inner: ManuallyDrop<T>, n: i32 }
impl<T: std::fmt::Debug> I<T> { fn parts(self: Pin<&mut Self>) -> (Pin<&mut T>, i32) { let this = unsafe { self.get_unchecked_mut() }; let p = unsafe { Pin::new_unchecked(&mut this.inner) }; (unsafe { p.map_unchecked_mut(|v| &mut **v) }, this.n) }
 fn seen(self: Pin<&Self>) -> Pin<&T> { unsafe { self.map_unchecked(|s| &s.inner).map_unchecked(|v| &**v) } } }
fn main() { let mut i = I { inner: ManuallyDrop::new(vec![1, 2]), n: 7 }; { let mut p = unsafe { Pin::new_unchecked(&mut i) }; let (mut v, n) = p.as_mut().parts(); v.push(n); println!("{:?} {}", v, v.len()); println!("{:?}", p.as_ref().seen().first()); } let mut j = I { inner: ManuallyDrop::new(5u8), n: 1 }; let p = unsafe { Pin::new_unchecked(&mut j) }; let (mut v, _) = p.parts(); *v += 1; println!("{}", *j.inner); }
