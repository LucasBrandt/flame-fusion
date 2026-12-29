use std::mem::{size_of, size_of_val, align_of_val};
struct P<T: ?Sized>([u16; 3], T);
struct In([u32]);
struct Out(u8, In);
trait Tr { type D: ?Sized; }
struct W<A: Tr> { v: u8, d: A::D }
struct Q; impl Tr for Q { type D = In; }
fn main() {
    let x: Box<P<P<[u8; 3]>>> = Box::new(P([1; 3], P([2; 3], [7; 3])));
    println!("{} {}", size_of_val(&*x), align_of_val(&*x));
    let y: Box<P<P<[u8]>>> = x;
    println!("{} {} {}", size_of_val(&*y), align_of_val(&*y), y.1.1[2]);
    println!("{} {} {} {}", size_of::<&Out>(), size_of::<&W<Q>>(), size_of::<&P<[u8]>>(), size_of::<Box<P<u8>>>());
    let z: &P<[u32]> = &P([0; 3], [1u32, 2]); println!("{} {}", size_of_val(z), align_of_val(z));
    let p = &z.1[1] as *const u32 as usize - z as *const P<[u32]> as *const u8 as usize; println!("{p}");
}
