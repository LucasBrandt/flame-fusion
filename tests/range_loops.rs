fn f(r: &mut std::ops::Range<i32>) { for x in &mut *r { println!("{x}"); if x == 2 { break } } println!("{r:?}"); for x in r { print!("{x}") } println!(); }
struct S { r: std::ops::RangeInclusive<u8> }
impl S { fn go(&mut self) { for x in &mut self.r { if x > 252 { break } } println!("{:?}", self.r); for _ in self.r.by_ref() {} println!("{:?} {}", self.r, self.r.is_empty()); } }
fn main() { let mut r = 0..6; f(&mut r); println!("{r:?}"); S { r: 250..=255 }.go();
 let mut r = 0..6; let q = &mut r; for x in q { if x == 1 { break } } println!("{r:?}");
 let mut v = vec![0..3, 5..9]; for x in &mut v[1] { if x == 6 { break } } println!("{v:?}");
 for r in &mut v { for x in r { print!("{x} "); break } } println!("{v:?}");
 for r in v.iter_mut() { for x in &mut *r { print!("{x} ") } } println!("{v:?}");
 let mut r = 0u8..; for x in &mut r { if x == 3 { break } } println!("{r:?}");
 let mut b = Box::new(0..5); for x in &mut *b { if x == 3 { break } } println!("{b:?}");
 let mut o = Some(0..5); if let Some(r) = &mut o { for x in r { if x == 3 { break } } } println!("{o:?}");
 let mut r = (0..5, 1); for x in &mut r.0 { if x == 3 { break } } println!("{r:?}");
 let mut z = 0..9; for (x, y) in (&mut z).zip(0..2) { print!("{x}{y} "); } println!("{z:?}");
}
