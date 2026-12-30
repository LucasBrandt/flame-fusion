use std::mem::{align_of, size_of, size_of_val};
trait Tr { fn go(&self) -> u8 { 1 } }
impl<T> Tr for std::vec::IntoIter<T> {}
impl<'a, T> Tr for std::slice::Iter<'a, T> {}
impl<'a, T> Tr for std::slice::IterMut<'a, T> {}
impl<'a> Tr for std::str::Chars<'a> {}
impl<'a> Tr for std::str::Bytes<'a> {}
impl<T> Tr for std::option::IntoIter<T> {}
struct Held<I> { n: u8, it: I }
fn sizes<I: Tr>(it: I) { println!("{} {} {} {} {}", size_of::<I>(), align_of::<I>(), size_of::<Option<I>>(), size_of::<Option<Option<I>>>(), size_of_val(&Held { n: it.go(), it })); }
fn main() {
    sizes(vec![1u8, 2].into_iter());
    sizes(vec!["a".to_string()].into_iter());
    sizes([1u8, 2].iter());
    sizes([1u64, 2].iter_mut());
    sizes("abc".chars());
    sizes("abc".bytes());
    sizes(Some(3u8).into_iter());
    sizes(Some("s".to_string()).into_iter());
    println!("{}", size_of::<std::vec::IntoIter<(u8, u16)>>());
}
