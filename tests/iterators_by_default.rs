// std's iterators have a `default()`: one with nothing in it.
use std::collections::{btree_map, btree_set, hash_map, linked_list, BTreeMap};
use std::iter::{Chain, Cloned, Copied, Empty, Enumerate, Flatten, Fuse, RepeatN, Rev};
use std::mem::take;
use std::{slice, str, vec};

#[derive(Clone)]
struct Loud;
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop");
    }
}
#[derive(Default)]
struct Walk<'a> {
    left: slice::Iter<'a, u8>,
    owned: vec::IntoIter<String>,
    text: Option<str::Chars<'a>>,
    n: usize,
}

fn main() {
    let r = RepeatN::<Loud>::default();
    println!("{}", r.count());
    let mut r: RepeatN<i32> = Default::default();
    println!("{:?} {:?}", r.next(), r.len());
    println!("{:?}", Empty::<i32>::default().next());
    println!("{:?} {:?}", slice::Iter::<u8>::default().as_slice(), slice::IterMut::<u8>::default().len());
    println!("{:?}", vec::IntoIter::<Loud>::default().next().is_none());
    let rev: Rev<slice::Iter<i32>> = Default::default();
    println!("{}", rev.sum::<i32>());
    println!("{:?}", Cloned::<slice::Iter<i32>>::default().next());
    println!("{:?}", Copied::<slice::Iter<i32>>::default().next());
    println!("{:?}", Enumerate::<slice::Iter<i32>>::default().next());
    println!("{:?}", Fuse::<slice::Iter<i32>>::default().next());
    println!("{:?}", Flatten::<vec::IntoIter<Vec<i32>>>::default().next());
    println!("{:?}", Chain::<slice::Iter<i32>, slice::Iter<i32>>::default().next());
    println!("{:?} {:?}", btree_map::Iter::<i32, i32>::default().next(), btree_map::IntoIter::<i32, i32>::default().next());
    println!("{:?} {:?}", btree_map::Keys::<i32, i32>::default().len(), btree_set::Iter::<i32>::default().next());
    println!("{:?} {:?}", hash_map::Iter::<i32, i32>::default().next(), hash_map::IntoIter::<i32, i32>::default().next());
    println!("{:?}", linked_list::Iter::<i32>::default().next());

    let mut w = Walk { left: [1, 2, 3].iter(), owned: vec!["a".to_string()].into_iter(), text: Some("xy".chars()), n: 1 };
    println!("{:?}", w.left.next());
    let old = take(&mut w);
    println!("{} {} {} {}", w.left.len(), w.owned.len(), w.text.is_none(), w.n);
    println!("{:?} {:?} {:?} {}", old.left.as_slice(), old.owned.as_slice(), old.text.map(|t| t.as_str()), old.n);
    let mut keys = vec![3, 4, 5].into_iter();
    keys.next();
    let rest = take(&mut keys);
    println!("{:?} {:?}", rest.collect::<Vec<_>>(), keys.next());
    by_glob::show();
    let map = BTreeMap::from([(1, 2)]);
    let mut all = map.iter();
    println!("{:?} {:?}", take(&mut all).next(), all.next());
}

mod by_glob {
    use std::collections::btree_map::*;
    use std::iter::*;
    pub fn show() {
        let mut r: Rev<std::ops::Range<i32>> = (0..3).rev();
        let e: Empty<i32> = Empty::default();
        let k: Keys<i32, i32> = Keys::default();
        println!("{:?} {} {}", r.next(), e.count(), k.len());
    }
}
