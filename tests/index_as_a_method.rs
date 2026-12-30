// A trait of the program's own whose method is called `index`, for things that std can be indexed with or that can be indexed.
mod index {
    pub trait Index {
        fn index<'v>(&self, v: &'v Vec<i32>) -> Option<&'v i32>;
        fn index_mut<'v>(&self, v: &'v mut Vec<i32>) -> Option<&'v mut i32>;
    }
    impl Index for usize {
        fn index<'v>(&self, v: &'v Vec<i32>) -> Option<&'v i32> { v.get(*self) }
        fn index_mut<'v>(&self, v: &'v mut Vec<i32>) -> Option<&'v mut i32> { v.get_mut(*self) }
    }
    impl Index for str {
        fn index<'v>(&self, v: &'v Vec<i32>) -> Option<&'v i32> { v.get(self.len()) }
        fn index_mut<'v>(&self, v: &'v mut Vec<i32>) -> Option<&'v mut i32> { v.get_mut(self.len()) }
    }
    impl Index for String {
        fn index<'v>(&self, v: &'v Vec<i32>) -> Option<&'v i32> { self.as_str().index(v) }
        fn index_mut<'v>(&self, v: &'v mut Vec<i32>) -> Option<&'v mut i32> { self.as_str().index_mut(v) }
    }
    impl<'s, T: ?Sized + Index> Index for &'s T {
        fn index<'v>(&self, v: &'v Vec<i32>) -> Option<&'v i32> { (*self).index(v) }
        fn index_mut<'v>(&self, v: &'v mut Vec<i32>) -> Option<&'v mut i32> { (*self).index_mut(v) }
    }
}
struct Item(Vec<i32>);
impl Item {
    fn get<I: index::Index>(&self, index: I) -> Option<&i32> { index.index(&self.0) }
    fn get_mut<I: index::Index>(&mut self, index: I) -> Option<&mut i32> { index.index_mut(&mut self.0) }
}
impl<I: index::Index> std::ops::Index<I> for Item {
    type Output = i32;
    fn index(&self, index: I) -> &i32 { index.index(&self.0).expect("no") }
}
impl<I: index::Index> std::ops::IndexMut<I> for Item {
    fn index_mut(&mut self, index: I) -> &mut i32 { index.index_mut(&mut self.0).expect("no") }
}
fn main() {
    let mut a = Item(vec![1, 2, 3]);
    let s = String::from("ab");
    println!("{:?} {:?} {:?} {:?}", a.get(1), a.get("a"), a.get(&s), a.get(s.clone()));
    println!("{} {} {}", a[0], a["ab"], a[&s]);
    a[&s] = 9; a["a"] += 1; *a.get_mut(0).unwrap() = 5; *a.get_mut(&s).unwrap() += 1;
    println!("{:?}", a.0);
}
