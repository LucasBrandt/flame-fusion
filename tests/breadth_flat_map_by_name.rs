struct S(i32); impl<'a> TryFrom<&'a mut i32> for S { type Error = (); fn try_from(x: &'a mut i32) -> Result<S, ()> { *x += 1; if *x > 2 { Ok(S(*x)) } else { Err(()) } } }
fn pos(x: &i32) -> Option<i32> { if *x > 2 { Some(*x) } else { None } }
fn two(x: &i32) -> [i32; 2] { [*x, 0] }
fn main() { let w = [1, 2, 3]; println!("{:?} {:?} {:?}", w.iter().flat_map(pos).size_hint(), w.iter().flat_map(two).size_hint(), w.iter().flat_map(two).collect::<Vec<_>>()); let mut v = vec![1, 2, 3]; for s in v.iter_mut().flat_map(S::try_from) { print!("{} ", s.0); } println!("{:?}", v); println!("{:?}", v.iter().flat_map(pos).collect::<Vec<_>>()); for i in v.iter().flat_map(pos).rev() { println!("{i}"); } println!("{:?}", v.iter().filter_map(pos).collect::<Vec<_>>()); }
