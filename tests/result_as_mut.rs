// as_mut and as_deref_mut of a Result, whose sides differ in how Ruby refers to them.
use std::ops::DerefMut;
fn main() {
    let mut q: Result<String, u8> = Err(1); if let Err(e) = q.as_mut() { *e += 5; } println!("{:?}", q); let mut q: Result<u8, String> = Err("a".into()); if let Err(e) = q.as_mut() { e.push('b'); } println!("{:?}", q); let mut q: Result<u8, String> = Ok(1); if let Ok(e) = q.as_mut() { *e += 5; } println!("{:?}", q);
    let r: &mut Result<&mut i32, String> = &mut Err("an error".to_string()); println!("{}", r.as_deref_mut() == Err(&mut "an error".to_string())); r.as_deref_mut().unwrap_err().push('!'); println!("{:?}", r);
    let r: &mut Result<&mut i32, u8> = &mut Err(4); println!("{}", r.as_deref_mut() == Err(&mut 4)); *r.as_deref_mut().unwrap_err() += 1; println!("{:?}", r);
    let r: &mut Result<String, u8> = &mut Err(4); println!("{}", r.as_deref_mut() == Err(&mut 4)); *r.as_deref_mut().unwrap_err() += 1; println!("{:?}", r);
    let r: &mut Result<Vec<i32>, u8> = &mut Ok(vec![1]); println!("{}", r.as_deref_mut() == Ok([1].as_mut_slice())); r.as_deref_mut().unwrap()[0] += 1; println!("{:?}", r);
}
