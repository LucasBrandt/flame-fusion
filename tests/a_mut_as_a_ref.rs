// A &mut where a & is wanted leads to the same place.
fn at<T>(x: &T) -> usize { x as *const T as usize }
fn at32(x: &u32) -> usize { x as *const u32 as usize }
fn um(x: &mut u32) -> bool { *x += 1; at(x) == at32(x) && at(&*x) == at32(x) && at(x) == x as *mut u32 as usize }
fn main() { let mut a = 1u32; println!("{}", um(&mut a)); let b = &mut a; println!("{}", at(b) == at32(b)); }
