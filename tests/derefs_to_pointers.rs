// A type of the program's that leads to a Box, a Pin or a `&mut`: what those have by a name comes first, a `&mut` to what
// they hold is one to that very place, and each `deref_mut` on the way is called.
mod lends {
    use std::ops::{Deref, DerefMut}; use std::pin::Pin; use std::rc::Rc; use std::borrow::Cow;
    struct Mine<T>(T);
    impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { println!("shared"); &self.0 } }
    impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("on the way"); &mut self.0 } }
    #[derive(Debug)] struct S(u8);
    impl AsMut<u8> for S { fn as_mut(&mut self) -> &mut u8 { println!("S's"); &mut self.0 } }
    impl AsRef<u8> for S { fn as_ref(&self) -> &u8 { println!("S's ref"); &self.0 } }
    pub fn main() {
        let mut o = Mine(Box::new(Some(3u8)));
        if let Some(x) = o.as_mut().as_mut() { *x += 1 } println!("{:?}", **o);
        { let r = &mut o; if let Some(x) = r.as_mut().as_mut() { *x += 1 } } println!("{:?} {:?}", **o, o.as_ref().as_ref().map(|x| *x + 1));
        let o = Mine(Rc::new(Some(3u8))); println!("{:?}", o.as_ref().as_ref().map(|x| *x + 1)); println!("{:?}", o.as_ref().is_some());
        let o: Mine<Cow<str>> = Mine(Cow::Borrowed("ab")); let s: &str = o.as_ref(); println!("{}", s);
        let mut o = Some(4u8); { let mut p = Mine(Pin::new(&mut o)); p.as_mut().replace(9); p.as_mut().set(Some(1)); println!("{:?}", p.as_ref().is_some()); } println!("{:?}", o);
        let mut p = Mine(Box::pin(Some(4u8))); p.as_mut().set(Some(5)); if let Some(x) = p.as_mut().as_pin_mut() { *x.get_mut() += 1; } println!("{:?}", p.as_ref()); println!("{:?}", **p);
        let mut b = Mine(Box::new(S(1))); let s: &mut S = b.as_mut(); s.0 += 1; println!("{:?}", b.0); *b.as_mut().as_mut() += 1; println!("{:?}", b.0); println!("{:?} {}", b.as_ref().0, b.as_ref().as_ref());
        let mut m = Mine(Mine(Box::new(Some(S(1))))); m.as_mut().take(); println!("{:?}", m.0.0);
        let mut m = Mine(Box::new(vec![1u8])); m.as_mut().push(2); println!("{:?}", m.0); let s: &Vec<u8> = m.as_ref(); println!("{}", s.len());
        let mut m = Mine(vec![1u8]); let s: &mut [u8] = m.as_mut(); s[0] = 2; println!("{:?}", m.0);
    }
}
mod references {
    use std::ops::{Deref, DerefMut};
    struct Mine<T>(T);
    impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { println!("shared"); &self.0 } }
    impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("on the way"); &mut self.0 } }
    pub fn main() { more();
        let mut o = Some(4u8); { let mut p = Mine(&mut o); p.replace(9); println!("{:?}", p.take()); **p = Some(3); } println!("{:?}", o);
        let mut o = 4u8; { let mut p = Mine(&mut o); **p += 1; let r: &mut u8 = &mut p; *r += 1; } println!("{:?}", o);
        let mut o = vec![1]; { let mut p = Mine(&mut o); p.push(1); p.sort(); } println!("{:?}", o);
    }
    fn whole(r: &mut &mut u8) { **r += 1 }
    fn more() { let mut o = 4u8; let mut p = Mine(&mut o); whole(&mut p); let mut q = Mine(Mine(&mut o)); let r: &mut u8 = &mut q; *r += 5; println!("{o}");
      let mut s = std::cell::RefCell::new(3u8); { let mut g = s.borrow_mut(); let r: &mut u8 = &mut g; *r += 1; } println!("{s:?}"); }
}
mod boxes {
    use std::ops::{Deref, DerefMut};
    struct Mine<T>(T);
    impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
    impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("on the way"); &mut self.0 } }
    trait Up { fn up(&mut self); }
    impl Up for u8 { fn up(&mut self) { *self += 1 } }
    pub fn main() { more::main();
        let mut m = Mine(Box::new(3u8)); println!("1"); **m = 5; println!("2"); m.up(); println!("{}", m);
        println!("3"); let r: &mut u8 = &mut m; *r += 1; println!("4"); *m = Box::new(9); println!("5"); *m.as_mut() += 1; println!("{}", m);
        let mut o = Mine(Box::new(Some(3u8))); println!("6"); o.take(); println!("7"); o.replace(1); println!("8"); if let Some(x) = o.as_mut().as_mut() { *x += 1 } println!("{:?}", **o);
        if let Some(x) = &mut **o { *x += 1 } println!("{:?}", **o);
    }
    impl std::fmt::Display for Mine<Box<u8>> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "<{}>", self.0) } }
    mod more { use super::*;
     fn boxes(b: &mut Box<u8>) { **b += 1; *b = Box::new(**b * 2); } fn opts(b: &mut Option<u8>) { b.take(); }
     pub fn main() { let mut m = Mine(Box::new(3u8)); boxes(&mut m); println!("{m}"); let mut m = Mine(Box::new(Some(3u8))); opts(&mut m); println!("{:?}", m.0); let mut m = Mine(Mine(Box::new(3u8))); boxes(&mut m); let r: &mut u8 = &mut m; *r += 1; println!("{}", m.0);
      let mut m = Mine(Box::new(vec![1])); let r: &mut Vec<u8> = &mut m; r.push(1); let r: &mut [u8] = &mut m; r[0] = 4; println!("{:?}", m.0); } }
}
mod pins {
    use std::pin::{pin, Pin}; use std::ops::{Deref, DerefMut};
    struct Loud(u8);
    impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
    struct Mine<T>(T);
    impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
    impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("on the way"); &mut self.0 } }
    pub fn main() {
        let mut m = Mine(Box::pin(Some(Loud(1)))); m.set(None); println!("{}", m.is_none());
        let mut p: Pin<Mine<Box<Option<u8>>>> = unsafe { Pin::new_unchecked(Mine(Box::new(Some(1)))) }; p.as_mut(); 
        let mut p = Pin::new(Mine(Box::new(3u8))); p.set(Box::new(4)); println!("{}", *p);
        let mut p = Pin::new(Mine(4u8)); p.set(7); println!("{}", *p); println!("{}", p.as_mut()); println!("{}", p.as_ref());
    }
}
fn main() {
    lends::main();
    references::main();
    boxes::main();
    pins::main();
}
