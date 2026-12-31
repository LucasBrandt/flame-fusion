// A Cow of something with a ToOwned of its own; a copy of one that borrows borrows the same.
use std::borrow::*; use std::path::*; use std::ffi::*;
#[derive(Debug)] struct Own(String); #[derive(Debug)] #[repr(transparent)] struct Bor(str); impl Bor { fn new(s: &str) -> &Bor { unsafe { &*(s as *const str as *const Bor) } } } impl Borrow<Bor> for Own { fn borrow(&self) -> &Bor { Bor::new(&self.0) } } impl ToOwned for Bor { type Owned = Own; fn to_owned(&self) -> Own { print!("owning "); Own(self.0.to_string()) } }
#[derive(Debug)] struct Row([i32]); #[derive(Debug)] struct Table { cells: Vec<i32>, made: bool }
fn show(c: &Cow<Bor>) -> &'static str { match c { Cow::Borrowed(_) => "borrowed", Cow::Owned(_) => "owned" } }
fn main() {
    let mut c: Cow<Bor> = Cow::Borrowed(Bor::new("c")); let d = c.clone(); println!("{} {}", show(&c), show(&d)); c.to_mut().0.push('!'); c.to_mut().0.push('?'); println!("{c:?} {d:?} {}", show(&c)); let o = c.into_owned(); println!("{o:?}"); println!("{:?}", d.into_owned());
    let e = Cow::<Bor>::Owned(Own("e".into())).clone(); println!("{e:?}"); let v: Vec<Own> = [Cow::Borrowed(Bor::new("v"))].into_iter().map(Cow::into_owned).collect(); println!("{v:?}");
    let mut p: Cow<Path> = Cow::Borrowed(Path::new("a")); let q = p.clone(); p.to_mut().push("b"); println!("{p:?} {q:?} {:?}", q.clone().into_owned()); let s: Cow<OsStr> = OsStr::new("x").into(); println!("{:?}", s.into_owned());
    let mut t: Cow<str> = "t".into(); let u = t.clone(); t.to_mut().push('1'); t += "2"; println!("{t} {u} {}", t.clone()); let mut l: Cow<[i32]> = Cow::Borrowed(&[1, 2]); let m = l.clone(); l.to_mut().push(3); println!("{l:?} {m:?}"); let mut z: Cow<str> = Cow::Owned("z".into()); let y = z.clone(); z.to_mut().push('y'); println!("{z} {y}"); let _ = (Table { cells: vec![], made: true }.cells.len(), Table { cells: vec![], made: true }.made);
}
