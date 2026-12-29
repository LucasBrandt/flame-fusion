// Unions over numbers and arrays.
use std::mem::MaybeUninit; union U { a: u32, b: [u8; 4] }
fn main() { let mut w = 7u32; { let u = unsafe { &mut *(&mut w as *mut u32 as *mut U) }; u.b = [1, 1, 0, 0]; } println!("{}", w); { let u = unsafe { &mut *(&mut w as *mut u32 as *mut U) }; unsafe { u.b[2] = 1; } } println!("{}", w);
  { let u = unsafe { &mut *(&mut w as *mut u32 as *mut MaybeUninit<[u8; 4]>) }; u.write([5, 0, 0, 0]); } println!("{}", w); let mut f = [1u16, 2]; { let u = unsafe { &mut *(f.as_mut_ptr() as *mut U) }; u.a = 0x30004; *u = U { a: u32::from_le_bytes([9, 0, 8, 0]) }; } println!("{:?}", f); }
