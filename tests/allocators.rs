use std::alloc::{Allocator, AllocError, Global, Layout, System};
use std::ptr::NonNull; use std::cell::Cell; use std::fmt::Debug;
#[derive(Default)] struct Count { n: Cell<usize>, live: Cell<isize> }
unsafe impl Allocator for Count {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { self.n.set(self.n.get() + 1); self.live.set(self.live.get() + l.size() as isize); Global.allocate(l) }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { self.live.set(self.live.get() - l.size() as isize); unsafe { Global.deallocate(p, l) } }
}
struct No; unsafe impl Allocator for No { fn allocate(&self, _: Layout) -> Result<NonNull<[u8]>, AllocError> { Err(AllocError) } unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {} }
struct Stack<T, H: Allocator = Global> { p: NonNull<T>, cap: usize, len: usize, h: H }
impl<T> Stack<T> { fn new() -> Self { Stack { p: NonNull::dangling(), cap: 0, len: 0, h: Global } } }
impl<T, H: Allocator> Stack<T, H> {
    fn new_in(h: H) -> Self { Stack { p: NonNull::dangling(), cap: 0, len: 0, h } }
    fn push(&mut self, x: T) -> Result<(), AllocError> {
        if self.len == self.cap {
            let new = (self.cap * 2).max(2); let l = Layout::array::<T>(new).unwrap();
            let p = if self.cap == 0 { self.h.allocate(l)? } else { unsafe { self.h.grow(self.p.cast(), Layout::array::<T>(self.cap).unwrap(), l)? } };
            self.p = p.cast(); self.cap = new;
        }
        unsafe { self.p.as_ptr().add(self.len).write(x) } self.len += 1; Ok(())
    }
    fn pop(&mut self) -> Option<T> { if self.len == 0 { None } else { self.len -= 1; Some(unsafe { self.p.as_ptr().add(self.len).read() }) } }
}
impl<T, H: Allocator> Drop for Stack<T, H> { fn drop(&mut self) { while self.pop().is_some() {} if self.cap > 0 { unsafe { self.h.deallocate(self.p.cast(), Layout::array::<T>(self.cap).unwrap()) } } } }
fn fill<H: Allocator>(h: H) -> usize { let mut s = Stack::new_in(h); for i in 0..5 { s.push(format!("{i}")).unwrap(); } s.pop().map_or(0, |x| x.len()) }
fn show(e: &dyn Debug) { println!("{e:?}"); }
fn main() {
    let mut s = Stack::new(); for i in 0..9u32 { s.push(i * i).unwrap(); } println!("{:?} {:?} {}", s.pop(), s.pop(), s.cap);
    let c = Count::default(); println!("{} {} {}", fill(&c), c.n.get(), c.live.get()); println!("{}", fill(System));
    let r = Stack::<u8, No>::new_in(No).push(1); show(&r); println!("{}", r.unwrap_err());
    let z = Count::default().allocate_zeroed(Layout::new::<[u8; 5]>()).unwrap(); println!("{:?} {}", unsafe { z.as_ref() }, z.len());
}
