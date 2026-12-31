use std::alloc::*;
use std::ptr::NonNull;
use std::cell::Cell;
struct Say<'a>(&'a Cell<i32>);
unsafe impl Allocator for Say<'_> {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { self.0.set(self.0.get() + 1); println!("get {} {}", l.size(), l.align()); Global.allocate(l) }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { println!("give {} {}", l.size(), l.align()); unsafe { Global.deallocate(p, l) } }
}
struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn one<T, A: Allocator>(x: T, a: A) -> Box<T, A> { Box::new_in(x, a) }
fn many<A: Allocator>(a: A) -> Vec<u16, A> { let mut v = Vec::new_in(a); v.push(1); v.extend_from_slice(&[2, 3, 4, 5]); v }
fn len<T, A: Allocator>(v: &Vec<T, A>) -> usize { v.len() }
struct Holds<T, A: Allocator = Global> { v: Vec<T, A>, b: Option<Box<T, A>> }
impl<T: Copy, A: Allocator> Holds<T, A> { fn sum(&self, f: impl Fn(T) -> u32) -> u32 { self.v.iter().map(|x| f(*x)).sum::<u32>() + self.b.as_ref().map_or(0, |b| f(**b)) } }
fn main() {
    let c = Cell::new(0);
    let b = one(D(1), Say(&c));
    println!("{}", b.0);
    drop(b);
    let v = many(Say(&c));
    println!("{v:?} {}", len(&v));
    let w = many(Global);
    println!("{w:?} {}", len(&w));
    println!("{}", Holds { v, b: Some(one(9, Say(&c))) }.sum(|x| x as u32));
    println!("{}", Holds { v: w, b: None }.sum(|x| x as u32));
    let b = one(D(2), Say(&c));
    let (p, a) = Box::into_raw_with_allocator(b);
    unsafe { (*p).0 += 1; }
    println!("{}", a.0.get());
    let b = unsafe { Box::from_raw_in(p, a) };
    println!("{} {}", Box::allocator(&b).0.get(), unsafe { (*Box::as_ptr(&b)).0 });
    drop(b);
    let r = Box::leak(one(5u8, Say(&c)));
    *r += 1;
    println!("{r}");
    let s = Box::leak(Box::new(7)); *s += 1; println!("{s}");
    let say = Say(&c);
    let v = many(&say).into_boxed_slice().into_vec();
    println!("{}", v.len());
    let x = one(D(8), Say(&c));
    println!("{}", (*x).0);
}
