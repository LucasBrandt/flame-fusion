struct Bucket<K>(K); #[repr(transparent)] struct Sl<K> { e: [Bucket<K>] }
impl<K> Sl<K> { fn from_boxed(e: Box<[Bucket<K>]>) -> Box<Self> { unsafe { Box::from_raw(Box::into_raw(e) as *mut Self) } } }
impl<K> Default for Box<Sl<K>> { fn default() -> Self { Sl::from_boxed(Box::default()) } }
fn main() { let b: Box<Sl<i32>> = Box::default(); println!("{}", b.e.len()); let c: Box<[u8]> = Box::default(); let d: Box<str> = Default::default(); let e: Box<(i32, String)> = Box::default(); println!("{:?} {:?} {:?}", c, d, e); }
