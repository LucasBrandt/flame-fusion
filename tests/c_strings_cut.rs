// exit: 101
use std::ffi::CStr; use std::num::NonZero; use std::ptr::NonNull;
fn main() { let c = c"hello"; println!("{:?} {:?}", &c[1..], &c[5..]); println!("{:?}", c"a…b\xff"); println!("{:?} {:?}", NonZero::<char>::new('\0'), NonZero::<char>::new('a'));
 let mut s = c"lorem".to_owned(); CStr::from_bytes_with_nul(b"ipsum\0").unwrap().clone_into(&mut s); println!("{s:?}");
 let mut x = 5; let p = NonNull::from(&mut x); println!("{}", p == p); println!("{:?}", &c[6..]); }
