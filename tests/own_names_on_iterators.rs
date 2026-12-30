// All of std's iterators are one type here, but each has methods that others do not have: where an iterator
// has none by that name, the program's is meant.
#![allow(warnings)]
use std::collections::*;
use std::ops::{Range, RangeFrom, RangeInclusive};

macro_rules! ask {
    ($($name:ident: $t:ty = $v:expr;)*) => { $({
        trait Own {
            fn $name(&mut self)
            where
                Self: Sized,
            {
                print!("ours: ");
            }
        }
        impl Own for $t {}
        let mut x: $t = $v;
        let _ = x.$name();
        println!("{} of {}", stringify!($name), stringify!($t));
    })* };
}

// A Box stays one, whatever else there is to know about iterators.
struct Bytes(&'static str);
impl From<Vec<u8>> for Bytes {
    fn from(v: Vec<u8>) -> Bytes {
        if v.len() == 1 {
            return Bytes::from(v.into_boxed_slice());
        }
        Bytes("a Vec")
    }
}
impl From<Box<[u8]>> for Bytes {
    fn from(b: Box<[u8]>) -> Bytes {
        Bytes("a Box")
    }
}

fn main() {
    ask! {
        len: Range<u64> = 1..2;
        len: Range<u8> = 1..2;
        len: RangeInclusive<u8> = 1..=2;
        len: RangeInclusive<i32> = 1..=2;
        len: RangeFrom<u8> = 1..;
        len: std::str::CharIndices<'static> = "ab".char_indices();
        len: std::str::Bytes<'static> = "ab".bytes();
        len: std::str::Lines<'static> = "ab".lines();
        len: std::slice::Iter<'static, i32> = [1, 2].iter();
        len: hash_map::IntoIter<i32, i32> = HashMap::new().into_iter();
        next_back: hash_map::IntoIter<i32, i32> = HashMap::new().into_iter();
        as_str: std::str::Chars<'static> = "ab".chars();
        as_str: std::str::Bytes<'static> = "ab".bytes();
        as_slice: std::vec::IntoIter<i32> = vec![1].into_iter();
        as_slice: vec_deque::IntoIter<i32> = VecDeque::new().into_iter();
        allocator: std::vec::IntoIter<i32> = vec![1].into_iter();
        allocator: hash_set::IntoIter<i32> = HashSet::new().into_iter();
    }
    let v = vec![1u8];
    println!("{}", std::mem::size_of_val(v.allocator()) + std::mem::size_of_val(v.into_iter().allocator()));
    println!("{} {}", Bytes::from(vec![1]).0, Bytes::from(vec![1, 2]).0);
}
