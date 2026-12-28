use std::cell::Cell; use std::mem::MaybeUninit;
struct Bump<'a>(&'a Cell<i32>);
impl<'a> Drop for Bump<'a> { fn drop(&mut self) { self.0.set(self.0.get() + 1); } }
struct CapErr<T = ()> { element: T }
impl<T> CapErr<T> { const fn new(element: T) -> Self { CapErr { element } } }
struct AV<T, const N: usize> { xs: [MaybeUninit<T>; N], len: usize }
impl<T, const N: usize> AV<T, N> {
    fn new() -> Self { unsafe { AV { xs: MaybeUninit::uninit().assume_init(), len: 0 } } }
    fn try_push(&mut self, element: T) -> Result<(), CapErr<T>> {
        if self.len < N { unsafe { self.xs.as_mut_ptr().add(self.len).cast::<T>().write(element); } self.len += 1; Ok(()) } else { Err(CapErr::new(element)) }
    }
}
fn main() {
    let flag = &Cell::new(0);
    let mut a = AV::<_, 1>::new();
    let x = a.try_push(vec![Bump(flag)]); println!("{} {}", x.is_ok(), flag.get());
    let y = a.try_push(vec![Bump(flag), Bump(flag)]); println!("{}", flag.get());
    drop(y); println!("{}", flag.get());
    drop(a); println!("{}", flag.get());
}
