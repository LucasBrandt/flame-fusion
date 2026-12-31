// Where the closure of a flat_map makes one item at most, std asks for that in the closure itself, which has the consumer's in it.
use std::iter; use std::iter::once;
mod m { pub fn once(x: u32) -> std::iter::Take<std::iter::Repeat<u32>> { std::iter::repeat(x).take(2) } }
struct D(u32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn main() {
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(move |x| { let _ = &d; once(x) }).fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(move |x| { let _ = &d; m::once(x) }).fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(move |x| { let _ = &d; let y = x; iter::once_with(move || y).map(|x| x + 1) }).fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(move |_| { let _ = &d; iter::empty::<u32>() }).fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(move |x| { let _ = &d; Some(x).into_iter().filter(|x| *x > 1) }).fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(move |x| { let _ = &d; [x].into_iter() }).fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(move |x| { let _ = &d; match x { 0 => once(1), y => iter::once::<u32>(y) } }).fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).map(move |x| { let _ = &d; once(x) }).flatten().fold(0, move |a, b| { let _ = &e; a + b }));
    let d = D(1); let e = D(2); println!("{}", (0..3).flat_map(once).map(move |x| { let _ = &d; x }).fold(0, move |a, b| { let _ = &e; a + b }));
    let e = D(2); println!("{}", vec![once(1), once(2)].into_iter().flatten().fold(0, move |a, b| { let _ = &e; a + b }));
    println!("{:?} {:?} {:?}", (0..3).flat_map(|x| once(x)).size_hint(), (0..3).map(|x| once(x)).flatten().size_hint(), (0..3).flat_map(|x| Some(x).into_iter().map(|x| x + 1)).size_hint());
    println!("{:?}", (0..3).flat_map(|x| [x].into_iter().map(|x| x + 1)).size_hint());
}
