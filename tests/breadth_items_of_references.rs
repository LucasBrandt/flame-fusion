struct SW<'a>(&'a str); impl<'a, 'b> IntoIterator for &'a SW<'b> { type Item = char; type IntoIter = std::str::Chars<'b>; fn into_iter(self) -> Self::IntoIter { self.0.chars() } }
struct Q(Vec<i32>); impl<'a> IntoIterator for &'a Q { type Item = &'a i32; type IntoIter = std::slice::Iter<'a, i32>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }
fn a<'a, I, E>(a: &'a I) -> usize where &'a I: IntoIterator<Item = E> { size_of::<E>() }
fn b<I, E>(a: I) -> usize where I: IntoIterator<Item = E> { size_of::<E>() }
fn c<'a, I, T>(a: I) -> usize where I: IntoIterator<Item = &'a T>, T: 'a { size_of::<T>() }
fn main() {
    println!("{}", a(&SW("abc")));
    println!("{}", a(&Q(vec![])));
    println!("{}", b(&SW("abc")));
    println!("{}", a(&vec![1u8]));
    println!("{}", c(&["a"]));
    println!("{}", c(&vec!["a".to_string()]));
    println!("{}", c(&Q(vec![])));
    println!("{}", c(["a"].iter()));
}
