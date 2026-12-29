// as_deref_mut where a &mut is what is dereferenced.
use std::ops::DerefMut; use std::ptr;
fn main() {
    let mut val = 42; let r = &mut Some(&mut val); println!("{}", r.as_deref_mut() == Some(&mut 42)); if let Some(x) = r.as_deref_mut() { *x += 1; } println!("{}", val);
    let r = &mut Some(String::from("a result")); println!("{}", r.as_deref_mut() == Some(String::from("a result").deref_mut())); 
    let r: &mut Result<&mut i32, u8> = &mut Ok(&mut val); println!("{}", r.as_deref_mut() == Ok(&mut 43));
    let mut b = Some(Box::new(5)); println!("{}", b.as_deref_mut() == Some(&mut 5)); *b.as_deref_mut().unwrap() += 1; println!("{:?} {:?}", b, b.as_deref());
}
