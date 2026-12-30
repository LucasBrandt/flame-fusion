use std::ops::Deref; trait Size { type Arr<T>: AsRef<[T]> + AsMut<[T]>; } struct U4; struct U2; impl Size for U4 { type Arr<T> = [T; 4]; } impl Size for U2 { type Arr<T> = [T; 2]; }
#[repr(transparent)] struct Array<T, U: Size>(U::Arr<T>);
impl<T, U: Size> Deref for Array<T, U> { type Target = [T]; fn deref(&self) -> &[T] { self.0.as_ref() } }
impl<T, U: Size> AsRef<[T]> for Array<T, U> { fn as_ref(&self) -> &[T] { self.0.as_ref() } }
impl<T, U, const N: usize> AsRef<[T; N]> for Array<T, U> where U: Size<Arr<T> = [T; N]> { fn as_ref(&self) -> &[T; N] { &self.0 } }
impl<T, U: Size, const N: usize> AsRef<Array<T, U>> for [T; N] where U: Size<Arr<T> = [T; N]> { fn as_ref(&self) -> &Array<T, U> { unsafe { &*(self as *const [T; N] as *const Array<T, U>) } } }
struct Core<R> { s: [u32; 2], r: std::marker::PhantomData<R> }
trait KeyIv { type K: Size; type I: Size; fn new(k: &Array<u8, Self::K>, i: &Array<u8, Self::I>) -> Self; }
impl<R> Core<R> { fn internal(key: &[u8; 4], iv: &[u8]) -> Self { let mut s = [0; 2]; { for (s, d) in key.chunks_exact(4).zip(s.iter_mut()) { *d = u32::from_le_bytes(s.try_into().unwrap()); } } s[1] = iv.len() as u32; Core { s, r: std::marker::PhantomData } } }
impl<R> KeyIv for Core<R> { type K = U4; type I = U2; fn new(key: &Array<u8, U4>, iv: &Array<u8, U2>) -> Self { Core::<R>::internal(key.as_ref(), iv.as_ref()) } }
fn main() { let k: Array<u8, U4> = Array([1, 2, 3, 4]); let i: Array<u8, U2> = Array([5, 6]); let c = Core::<u8>::new(&k, &i); println!("{:?}", c.s); let a: &Array<u8, U4> = [1u8, 2, 3, 4].as_ref(); println!("{}", a.len()); }
