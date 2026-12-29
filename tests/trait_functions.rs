use std::ops::Deref; use std::collections::*;
fn main() {
    let s = Some(String::from("x")); println!("{:?}", s.as_ref().map(Deref::deref) == Some("x"));
    let v = vec![String::from("a")]; let w: Vec<&str> = v.iter().map(Deref::deref).collect(); println!("{w:?}");
    let b = vec![Box::new(1)]; println!("{}", b.iter().map(Deref::deref).sum::<i32>());
    let h: HashSet<i32> = FromIterator::from_iter([1]); println!("{h:?}");
    let f: fn(std::vec::IntoIter<i32>) -> Vec<i32> = FromIterator::from_iter; println!("{:?}", f(vec![1, 2].into_iter()));
    println!("{:?}", v.iter().map(ToOwned::to_owned).collect::<Vec<String>>()); println!("{:?}", [1, 2].map(i64::from));
}
