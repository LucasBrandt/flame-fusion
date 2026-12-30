#[derive(Clone, Copy, Debug)] struct Z { _p: () } static S: Z = Z { _p: () }; static T: Z = Z { _p: () }; const C: Z = Z { _p: () };
#[inline(never)] fn at(z: &Z) -> *const Z { z }
fn main() { let c = S; assert!(&S as *const _ != &c as *const _); println!("{} {} {}", at(&S) == at(&c), at(&S) == at(&S), at(&c) == at(&c)); println!("{}", at(&S) == at(&C)); println!("{}", at(&c) == at(&C)); println!("{}", at(&T) == at(&c)); println!("{}", at(&C) == at(&C)); let b = Box::new(c); println!("{}", at(&b) == at(&c)); println!("{}", at(&b) == at(&S)); }
