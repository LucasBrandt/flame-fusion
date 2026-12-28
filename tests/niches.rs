use std::mem::*;
#[repr(u16)] #[derive(Clone,Copy)] enum W { A=0, B=300 }
#[derive(Clone,Copy)] enum E3 { A,B,C }
#[derive(Clone,Copy)] #[repr(u8)] enum H { A=0, B=200 }
#[derive(Clone,Copy)] #[repr(u8)] enum H2 { A=0, B=120 }
#[derive(Clone,Copy)] #[repr(u8)] enum H3 { A=10, B=120 }
#[derive(Clone,Copy)] #[repr(u8)] enum H4 { A=1, B=250 }
#[derive(Clone,Copy)] #[repr(u8)] enum H5 { A=100, B=250 }
#[derive(Clone,Copy)] #[repr(u8)] enum H6 { A=0, B=127 }
#[derive(Clone,Copy)] #[repr(u8)] enum H7 { A=0, B=128 }
#[derive(Clone,Copy)] #[repr(u8)] enum H8 { A=2, B=3 }
#[derive(Clone,Copy)] #[repr(i32)] enum I { A=-5, B=128 }
fn main(){ unsafe {
 println!("W {}", transmute::<Option<W>,u16>(None));
 println!("E3 {} {}", transmute::<Option<E3>,u8>(None), transmute::<Option<Option<E3>>,u8>(None));
 println!("H {} {} {} {} {} {} {} {}", transmute::<Option<H>,u8>(None), transmute::<Option<H2>,u8>(None), transmute::<Option<H3>,u8>(None), transmute::<Option<H4>,u8>(None), transmute::<Option<H5>,u8>(None), transmute::<Option<H6>,u8>(None), transmute::<Option<H7>,u8>(None), transmute::<Option<H8>,u8>(None));
 println!("I {}", transmute::<Option<I>,i32>(None));
 println!("char {:x} {:x} {:x} {:x}", transmute::<Option<char>,u32>(None), transmute::<Option<Option<char>>,u32>(None), transmute::<Option<Option<char>>,u32>(Some(None)), transmute::<Option<Option<Option<char>>>,u32>(None));
 println!("bool {:x} {:x} {:x}", transmute::<Option<bool>,u8>(None), transmute::<Option<Option<bool>>,u8>(None), transmute::<Option<Option<bool>>,u8>(Some(None)));
 println!("dur {:x?}", transmute::<Option<std::time::Duration>,[u32;4]>(None)[2]);
 println!("vec {:x?}", transmute::<Option<Vec<u8>>,[usize;3]>(None)[0]);
 println!("vec2 {:x?}", transmute::<Option<Option<Vec<u8>>>,[usize;3]>(None)[0]);
 println!("ord {:x} {:x}", transmute::<Option<std::cmp::Ordering>,u8>(None), transmute::<Option<Option<std::cmp::Ordering>>,u8>(None));
}}
