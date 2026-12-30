use std::ops::{Index, IndexMut, Deref, DerefMut};
trait Size { type Of<T>: AsRef<[T]> + AsMut<[T]>; } struct U1; struct U4; impl Size for U1 { type Of<T> = [T; 1]; } impl Size for U4 { type Of<T> = [T; 4]; }
struct Array<T, U: Size>(U::Of<T>);
impl<T, U: Size, I> Index<I> for Array<T, U> where [T]: Index<I> { type Output = <[T] as Index<I>>::Output; fn index(&self, i: I) -> &Self::Output { Index::index(self.0.as_ref(), i) } }
impl<T, U: Size, I> IndexMut<I> for Array<T, U> where [T]: IndexMut<I> { fn index_mut(&mut self, i: I) -> &mut Self::Output { IndexMut::index_mut(self.0.as_mut(), i) } }
type Block = Array<u8, U4>;
fn main() { let mut out: Array<Block, U1> = Array([Array([0, 1, 2, 3])]); fn wr(x: u16, o: &mut [u8]) { o[0] = x as u8; o[1] = (x >> 8) as u8; } wr(0x1234, &mut out[0][0x00..0x02]); wr(0x99, &mut out[0][0x02..0x04]); println!("{:?} {}", &out[0][..], out[0][1]); let _ = std::marker::PhantomData::<(Box<dyn Deref<Target = u8>>, Box<dyn DerefMut<Target = u8>>)>; }
