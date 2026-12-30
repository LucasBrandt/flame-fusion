// Parts of structs written over others, among them parts without a size, and read as yet another struct.
use std::mem::MaybeUninit; use std::ptr;
#[repr(C)] #[derive(Debug, Clone, Copy)] struct Odd<T, U> { a: U, b: U, d: T }
#[repr(C)] #[derive(Debug, Clone, Copy)] struct Even<U> { a: U, b: U }
#[repr(C)] #[derive(Debug, Clone, Copy)] struct No;
type A1 = Odd<i32, No>; type A2 = Even<A1>; type A3 = Odd<i32, A1>; type A5 = Odd<i32, A2>; type A4 = Even<A2>;
fn join<A: Copy, B: Copy, C: Copy>(a: A, b: B) -> C { let mut o: MaybeUninit<C> = MaybeUninit::uninit(); let p = o.as_mut_ptr() as *mut A; unsafe { ptr::write(p, a); ptr::write(p.add(1) as *mut B, b); o.assume_init() } }
fn items<A>(a: &A) -> &[i32] { unsafe { std::slice::from_raw_parts(a as *const A as *const i32, std::mem::size_of::<A>() / 4) } }
fn main() {
    let one = |d| A1 { a: No, b: No, d }; let two = |x, y| A2 { a: one(x), b: one(y) }; let three = |x, y, z| A3 { a: one(x), b: one(y), d: z };
    println!("{:?}", items(&three(1, 2, 3)));
    let c: A5 = join(two(1, 2), three(3, 4, 5)); println!("{:?}", items(&c)); println!("{:?}", c.d); println!("{}", c.b.b.d);
    let c: A5 = join(three(1, 2, 3), two(4, 5)); println!("{:?}", items(&c)); println!("{} {}", c.b.a.d, c.d);
    let c: A4 = join(one(1), three(2, 3, 4)); println!("{:?}", items(&c)); let c: A4 = join(three(1, 2, 3), one(4)); println!("{:?}", items(&c));
    let c: [i32; 5] = join(three(1, 2, 3), two(4, 5)); println!("{:?}", c); let c: A5 = join([1, 2], [3, 4, 5]); println!("{:?}", items(&c));
}
