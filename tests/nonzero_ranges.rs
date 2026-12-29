// Ranges of NonZero, constants inside functions, addresses of what char::encode_utf8 and array::from_ref give.
use std::ptr; use std::num::NonZero; use std::ffi::CStr;
const fn inner() { const T: [u32; 3] = { let mut a = [1u32, 2, 3]; unsafe { ptr::write_bytes(a.as_mut_ptr(), 0, 2); } a }; assert!(T[0] == 0 && T[2] == 3); const T2: u8 = 5; assert!(T2 == 5); }
const _: () = inner();
mod m { pub fn f() -> i32 { const X: i32 = 7; fn g() -> i32 { const X: i32 = 8; X } X + g() } }
fn nz(n: usize) -> NonZero<usize> { NonZero::new(n).unwrap() }
fn main() {
    inner(); println!("{}", m::f());
    for n in nz(1)..nz(4) { print!("{} ", n); } println!("{:?}", (nz(1)..=nz(21)).step_by(5).collect::<Vec<_>>());
    println!("{:?}", (nz(1)..nz(21)).rev().step_by(6).collect::<Vec<_>>()); println!("{:?} {:?}", (nz(3)..nz(9)).size_hint(), (nz(5)..nz(2)).size_hint());
    println!("{}", (NonZero::<u8>::MIN..=NonZero::<u8>::MAX).step_by(1).len()); let mut r = NonZero::new(254u8).unwrap()..=NonZero::<u8>::MAX; println!("{:?} {:?} {:?}", r.next(), r.next(), r.next());
    println!("{:?}", (NonZero::new(1u128).unwrap()..NonZero::<u128>::MAX).step_by(1).size_hint()); println!("{:?}", (nz(1)..=NonZero::<usize>::MAX).size_hint()); println!("{:?}", (nz(2)..nz(9)).nth(3));
    println!("{:?} {:?}", (NonZero::new(253u8).unwrap()..).take(2).collect::<Vec<_>>(), (nz(4)..).next());
    println!("{}", std::panic::catch_unwind(|| (NonZero::new(253u8).unwrap()..).take(3).count()).is_err());
    let s: &CStr = c"abcdef"; let p: *const CStr = ptr::from_ref(s); let b: *const [u8] = p as *const [u8]; println!("{} {}", b.len(), s.to_bytes_with_nul().len());
    const V: &&str = &"Hi"; const A: &[&str; 1] = std::array::from_ref(V); println!("{} {}", &[*V] == A, ptr::eq(V, &A[0]));
    let v = String::from("a"); let a: &[String; 1] = std::array::from_ref(&v); println!("{} {}", &[v.clone()] == a, a == &[v.clone()]); assert_eq!(&[v.clone()], a);
    let mut b = [0; char::MAX_LEN_UTF8]; let p = b.as_ptr(); let s = 'é'.encode_utf8(&mut b); println!("{} {}", s.as_ptr() == p, s); let mut w = [0u16; 2]; let p = w.as_ptr(); let s = '\u{1f4a9}'.encode_utf16(&mut w); println!("{} {:?}", s.as_ptr() == p, s);
}
