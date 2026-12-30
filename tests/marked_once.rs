use std::future::Future; use std::pin::Pin; use std::task::*; use std::marker::PhantomData;
struct B<T> { f: Option<T> } impl<T> Unpin for B<T> {}
impl<T, R> Future for B<T> where T: FnOnce() -> R + Send + 'static, R: Send + 'static { type Output = R; fn poll(mut self: Pin<&mut Self>, _c: &mut Context<'_>) -> Poll<R> { Poll::Ready((self.f.take().unwrap())()) } }
struct O<T>(PhantomData<T>); impl<T: Future> O<T> { const N: usize = 3; }
fn vt<T: Future>(_: &T) -> usize { O::<T>::N }
fn main() { more();
    let b: Box<dyn FnOnce() -> Result<i32, std::io::Error> + Send> = Box::new(|| Ok(1)); println!("{}", vt(&B { f: Some(b) }));
    println!("{}", vt(&B { f: Some(|| 1) }));
}
fn more() {
    use std::hash::*;
    let f: Box<dyn FnOnce() -> i32 + Send + Sync> = Box::new(|| 1); println!("{}", vt(&B { f: Some(f) }));
    let mut h = DefaultHasher::new(); let p = &raw const h; 1u8.hash(&mut h); let a = h.finish(); h = DefaultHasher::new(); 1u8.hash(&mut h); println!("{} {}", unsafe { (*p).finish() == a }, h.finish() == a);
}
