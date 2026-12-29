use std::mem::transmute;
#[repr(transparent)] struct Name(str);
#[repr(transparent)] #[derive(Debug)] struct Bytes { all: [u8] }
impl Name { fn new(s: &str) -> &Name { unsafe { transmute(s) } } fn text(&self) -> &str { unsafe { transmute(self) } } fn len(&self) -> usize { self.0.len() } }
impl Bytes { fn of(b: &mut [u8]) -> &mut Bytes { unsafe { transmute(b) } } }
fn main() {
    let n = Name::new("hello"); println!("{} {} {}", n.len(), n.text(), &n.0[1..3]);
    let mut v = vec![1u8, 2, 3]; let b = Bytes::of(&mut v[1..]); b.all[0] = 9; println!("{:?} {}", b, b.all.len()); println!("{v:?}");
    let b: Box<Name> = unsafe { transmute(Box::<str>::from("boxed")) }; println!("{}", b.len());
}
