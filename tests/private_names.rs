use std::ops::{Deref, DerefMut};
pub struct Inner { pub len: usize, pub name: String }
impl Inner { pub fn size(&self) -> usize { self.len } pub fn grow(&mut self) { self.len += 1; } fn own(&self) -> &str { "inner" } }
mod wrap {
    use super::*;
    pub struct W { len: &'static str, name: u8, inner: Inner }
    impl W {
        pub fn new() -> W { W { len: "w", name: 1, inner: Inner { len: 4, name: "in".into() } } }
        fn size(&self) -> &'static str { "private" }
        fn grow(&mut self) { self.name += 1; }
        fn own(&self) -> &str { "w" }
        pub fn all(&mut self) -> String { self.grow(); format!("{} {} {} {}", self.size(), self.len, self.name, self.own()) }
        pub(crate) fn near(&self) -> u8 { self.name }
    }
    impl Deref for W { type Target = Inner; fn deref(&self) -> &Inner { &self.inner } }
    impl DerefMut for W { fn deref_mut(&mut self) -> &mut Inner { &mut self.inner } }
    pub mod deeper { pub fn see(w: &super::W) -> String { format!("{} {}", w.len, w.size()) } }
    #[macro_export] macro_rules! peek { ($w:expr) => { $w.name.clone() } }
}
trait Size { fn size(&self) -> i32 { -1 } }
fn main() {
    let mut w = wrap::W::new();
    w.grow();
    println!("{} {} {} {} {}", w.size(), w.len, w.name, w.own(), w.near());
    println!("{} | {}", w.all(), wrap::deeper::see(&w));
    println!("{}", peek!(w)); w.name.push('!'); println!("{}", w.name);
    let t = (#[cfg(any())] 1, 2,); let u = (1, #[cfg(any())] 3,); println!("{t:?} {u:?} {:?}", (#[cfg(any())] 1, #[cfg(all())] 2));
}
