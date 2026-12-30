use std::mem::transmute;
fn al<A>(n: usize, u: &A) -> bool { let p: usize = unsafe { transmute(u) }; p & (n - 1) == 0 }
enum Tag<A, B> { VarA(A), VarB(B) }
const ZST: &() = unsafe { transmute(1usize) }; const ARR: &[u8; 0] = unsafe { transmute(1usize) };
fn main() { unsafe {
  let x = 7u32; let p: usize = transmute(&x); println!("{}", p == &x as *const u32 as usize); let r: &u32 = transmute(p); println!("{r}"); let q: *const u32 = transmute(&x); println!("{}", *q); let f: &f32 = transmute(&0x3f800000u32); println!("{f}");
  let a = [1u8, 2, 3, 4]; let b: &[u8; 4] = transmute(&a); println!("{b:?}"); let c: &[u16; 2] = transmute(&a); println!("{c:?}"); let mut m = 5i32; let mr: &mut u32 = transmute(&mut m); *mr += 1; println!("{m}"); let d: [u8; 4] = transmute(x); println!("{d:?}"); let n: u32 = transmute([1u8, 0, 0, 0]); println!("{n}"); let ch: char = transmute(97u32); println!("{ch}"); let o: Option<&u32> = transmute(&x); println!("{o:?}"); let z: usize = transmute(None::<&u32>); println!("{z}"); let bx: Box<i32> = transmute(Box::new(5u32)); println!("{bx}"); let s: &'static str = transmute::<&str, &'static str>("hi"); println!("{s}");
  println!("{} {} {}", al(8, &22u64), al(4, &23u32), al(1, &1u8)); for t in [Tag::VarA(1u64), Tag::VarB(2u32)] { match &t { Tag::VarA(a) => println!("{}", al(8, a)), Tag::VarB(b) => println!("{}", al(4, b)) } }
  println!("{}", match &() { ZST => 9 }); println!("{}", match b"" { ARR => 10 }); println!("{}", match 5usize { 5 => 1, _ => 2 });
} }
