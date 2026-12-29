use std::ops::{Deref, Index, Range};
#[repr(transparent)] #[derive(Debug, PartialEq)] struct Slice<T> { pub entries: [T] }
#[repr(transparent)] struct Name(str);
impl Name { fn new(s: &str) -> &Name { unsafe { &*(s as *const str as *const Name) } } fn len(&self) -> usize { self.0.len() } }
impl<T> Slice<T> {
    fn from(s: &[T]) -> &Slice<T> { unsafe { &*(s as *const [T] as *const Self) } }
    fn from_mut(s: &mut [T]) -> &mut Slice<T> { unsafe { &mut *(s as *mut [T] as *mut Self) } }
    fn boxed(b: Box<[T]>) -> Box<Self> { unsafe { Box::from_raw(Box::into_raw(b) as *mut Self) } }
    fn into_boxed(self: Box<Self>) -> Box<[T]> { unsafe { Box::from_raw(Box::into_raw(self) as *mut [T]) } }
    fn len(&self) -> usize { self.entries.len() } fn split(&self, at: usize) -> (&Self, &Self) { let (a, b) = self.entries.split_at(at); (Self::from(a), Self::from(b)) }
    fn iter(&self) -> std::slice::Iter<'_, T> { self.entries.iter() }
}
struct Own(Vec<(String, i32)>); impl Deref for Own { type Target = Slice<(String, i32)>; fn deref(&self) -> &Self::Target { Slice::from(&self.0) } }
impl<T> Index<Range<usize>> for Slice<T> { type Output = Slice<T>; fn index(&self, r: Range<usize>) -> &Slice<T> { Slice::from(&self.entries[r]) } }
fn main() {
    let mut v = vec![1, 2, 3, 4]; { let s = Slice::from_mut(&mut v[1..]); s.entries[0] = 20; s.entries.reverse(); println!("{s:?} {}", s.len()); } println!("{v:?}");
    let o = Own(vec![("a".into(), 1), ("b".into(), 2)]); println!("{} {:?} {:?}", o.len(), o.split(1), &o[1..2]); for (k, n) in o.iter() { println!("{k}{n}"); }
    let b = Slice::boxed(vec![1u8, 2].into_boxed_slice()); println!("{:?} {}", b, b.len()); println!("{:?}", b.into_boxed()); println!("{} {}", Name::new("héllo").len(), &Name::new("abc").0);
    println!("{}", Slice::from(&v[..2]) == Slice::from(&[1, 4])); let e: &Slice<i32> = Slice::from(&[]); println!("{e:?} {}", std::mem::size_of_val(e));
}
#[repr(C)] struct Head<T> { n: u8, rest: [T] }
#[test] fn t() { let h: &Head<u16> = unsafe { &*(std::ptr::slice_from_raw_parts([1u16, 2, 3, 4].as_ptr(), 3) as *const Head<u16>) }; assert_eq!(std::mem::size_of_val(h), 8); }
