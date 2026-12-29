// The same with impls for every `&mut T` and Box<T> that has the trait: a slice has not.
trait B { fn left(&self) -> usize; fn put(&mut self, s: &[u8]); fn put_u8(&mut self, n: u8) { let s = [n]; self.put(&s); } }
impl B for &mut [u8] { fn left(&self) -> usize { self.len() } fn put(&mut self, s: &[u8]) { let (a, b) = std::mem::replace(self, &mut []).split_at_mut(s.len()); a.copy_from_slice(s); *self = b; } }
impl<T: B + ?Sized> B for Box<T> { fn left(&self) -> usize { (**self).left() } fn put(&mut self, s: &[u8]) { (**self).put(s) } fn put_u8(&mut self, n: u8) { (**self).put_u8(n) } } impl<T: B + ?Sized> B for &mut T { fn left(&self) -> usize { (**self).left() } fn put(&mut self, s: &[u8]) { (**self).put(s) } fn put_u8(&mut self, n: u8) { (**self).put_u8(n) } }
impl B for Vec<u8> { fn left(&self) -> usize { 999 } fn put(&mut self, s: &[u8]) { self.extend_from_slice(s) } }
fn run<T: ?Sized>(make: impl Fn(&mut [u8]) -> &mut T) where for<'r> &'r mut T: B {
    let mut buf = [b'X'; 5]; let mut s = make(&mut buf[..]); s.put(b"ab"); s.put_u8(b'c'); println!("{}", s.left()); s.put_u8(b'd'); println!("{} {:?}", s.left(), &buf[..]);
}
fn main() { run(|x| x); let mut v = vec![1]; v.put_u8(3); println!("{v:?} {}", v.left()); let mut a = [0u8; 3]; let mut s = &mut a[..]; s.put_u8(9); s.put_u8(8); println!("{} {a:?}", s.left()); }
