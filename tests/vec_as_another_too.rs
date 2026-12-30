// The same for lists of other wrappers, and of numbers.
use std::mem::{self, MaybeUninit, ManuallyDrop}; use std::cell::Cell; use std::num::Wrapping;
#[repr(transparent)] #[derive(Debug, Clone, Copy, PartialEq)] struct Id(u32);
#[repr(transparent)] #[derive(Debug, Clone)] struct Name(String);
fn grow(v: &mut Vec<u32>) { v.extend([8, 7]); v.sort(); v.retain(|x| *x != 8); for x in v.iter_mut() { *x += 1; } v.insert(1, 100); v.truncate(4); v.dedup(); }
fn first<T>(v: &mut Vec<MaybeUninit<T>>) -> &mut Vec<T> { unsafe { mem::transmute(v) } }
fn main() {
    let mut ids = vec![Id(3), Id(1)]; grow(unsafe { mem::transmute(&mut ids) }); println!("{:?}", ids);
    let n: Vec<u32> = unsafe { mem::transmute(ids) }; println!("{:?} {}", n, n.iter().max().unwrap());
    let mut names: Vec<Name> = unsafe { mem::transmute(vec!["a".to_string(), "b".to_string()]) };
    names[0].0.push('!'); let s: &mut Vec<String> = unsafe { mem::transmute(&mut names) }; s[1].push('?'); s.push("c".into()); s.swap(0, 2); println!("{:?}", names);
    let mut u: Vec<MaybeUninit<String>> = Vec::with_capacity(4); u.push(MaybeUninit::uninit()); u.push(MaybeUninit::new("x".into()));
    let v = first(&mut u); v.push("y".to_string()); v[1].push('z'); println!("{} {}", v.len(), v[1..].join("-"));
    println!("{}", unsafe { u[2].assume_init_ref() }); first(&mut u).truncate(1); println!("{}", u.len());
    let c: Vec<Cell<i32>> = unsafe { mem::transmute(vec![1, 2]) }; c[0].set(9); println!("{:?}", c);
    let w: Vec<Wrapping<u8>> = unsafe { mem::transmute(vec![255u8, 1]) }; println!("{}", (w[0] + w[1]).0);
    let m: Vec<ManuallyDrop<String>> = unsafe { mem::transmute(vec!["m".to_string()]) }; println!("{}", m[0].len());
    let f: Vec<f32> = unsafe { mem::transmute(vec![0x3f800000u32, 0x40000000]) }; println!("{:?}", f);
    let mut a = vec![1u32, 2, 3]; { let b: &mut Vec<Id> = unsafe { mem::transmute(&mut a) }; let p = b.as_mut_ptr(); unsafe { *p.add(1) = Id(20); } b.pop(); let last = b.last_mut().unwrap(); last.0 += 1; mem::swap(b, &mut vec![Id(5), Id(21)]); } println!("{:?}", a);
    let mut a = vec![1i32, 2]; { let b: &mut Vec<u32> = unsafe { mem::transmute(&mut a) }; let old = mem::take(b); println!("{:?}", old); *b = vec![u32::MAX]; } println!("{:?}", a);
}
