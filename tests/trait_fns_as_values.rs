// Functions of std's traits, passed on, with and without what they are generic in.
mod u2 {
    use std::iter::FromIterator;
    use std::option::IntoIter as OptionIter;
    fn eq<T: Eq>(a: T, b: T) -> bool { a == b }
    pub fn main() {
        println!("{}", eq(vec![5], FromIterator::from_iter(Some(5).into_iter())));
        println!("{}", eq(FromIterator::from_iter(Some(5).into_iter()), vec![5]));
        { const C: fn(OptionIter<i32>) -> Vec<i32> = FromIterator::from_iter; println!("{}", eq(C(Some(5).into_iter()), FromIterator::from_iter(Some(5).into_iter()))); }
        { static C: fn(OptionIter<i32>) -> Vec<i32> = FromIterator::from_iter; println!("{}", eq(C(Some(5).into_iter()), FromIterator::from_iter(Some(5).into_iter()))); }
        let v: Vec<i32> = FromIterator::from_iter::<OptionIter<i32>>(Some(5).into_iter()); println!("{:?}", v);
        { const C: fn(OptionIter<i32>) -> Vec<i32> = FromIterator::from_iter::<OptionIter<i32>>; println!("{:?}", C(Some(5).into_iter())); }
        let c: fn(OptionIter<i32>) -> Vec<i32> = FromIterator::from_iter::<OptionIter<i32>>; println!("{:?}", c(Some(5).into_iter()));
        let v: i32 = std::iter::Sum::sum(vec![1, 2].into_iter()); println!("{:?}", v);
        let v: i32 = std::iter::Sum::sum::<std::vec::IntoIter<i32>>(vec![1, 2].into_iter()); println!("{:?}", v);
        let v: i32 = std::str::FromStr::from_str("5").unwrap(); println!("{:?}", v);
        let f: fn(&str) -> Result<i32, std::num::ParseIntError> = std::str::FromStr::from_str; println!("{:?}", f("5"));
        let f: fn(u8) -> u32 = From::from; println!("{:?}", f(5));
        let f: fn(u8) -> u32 = Into::into; println!("{:?}", f(5));
        let f: fn(u32) -> Result<u8, std::num::TryFromIntError> = TryFrom::try_from; println!("{:?}", f(500));
    }
}

mod u3 {
    use std::iter::*;
    pub fn main() {
        let v: Vec<_> = FromIterator::from_iter::<Vec<u8>>(vec![200, 1]); println!("{:?}", v[0].checked_add(100));
        let v: Vec<_> = FromIterator::from_iter::<[_; 2]>([200u8, 1]); println!("{:?}", v[0].checked_add(100));
        let v: i32 = Product::product::<std::vec::IntoIter<i32>>(vec![1, 2].into_iter()); println!("{:?}", v);
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().map(IntoIterator::into_iter).map(Sum::sum::<std::vec::IntoIter<i32>>).collect::<Vec<i32>>(); println!("{:?}", v);
    }
}

mod u4 {
    pub fn main() {
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().map(|x| { let t: std::vec::IntoIter<i32> = x.into_iter(); t.sum() }).collect(); println!("{:?}", v);
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().map(IntoIterator::into_iter).map(Iterator::sum).collect(); println!("{:?}", v);
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().map(IntoIterator::into_iter).map(|x| x.sum()).collect(); println!("{:?}", v);
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().map(IntoIterator::into_iter).map(|x: std::vec::IntoIter<i32>| x.sum()).collect(); println!("{:?}", v);
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().map(|x| x.into_iter()).map(|x| x.max().unwrap()).collect(); println!("{:?}", v);
    }
}

mod u5 {
    use std::collections::*;
    pub fn main() {
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().map(Vec::into_iter).map(Iterator::sum).collect(); println!("{:?}", v);
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].iter().map(<&Vec<i32>>::into_iter).map(Iterator::sum).collect(); println!("{:?}", v);
        let v: Vec<i32> = vec![vec![1, 2], vec![3]].iter().map(IntoIterator::into_iter).map(Iterator::sum).collect(); println!("{:?}", v);
        let v: Vec<usize> = vec![HashSet::from([1])].into_iter().map(IntoIterator::into_iter).map(Iterator::count).collect(); println!("{:?}", v);
        let v: Vec<usize> = vec![BTreeMap::from([(1, 2)])].into_iter().map(BTreeMap::into_iter).map(Iterator::count).collect(); println!("{:?}", v);
        let v: Vec<Option<i32>> = vec![Some(1), None].into_iter().map(IntoIterator::into_iter).map(|mut x| x.next()).collect(); println!("{:?}", v);
        let v: Vec<_> = vec![[1, 2], [2, 3]].into_iter().map(IntoIterator::into_iter).map(|mut x| x.next_back()).collect(); println!("{:?}", v);
        let v: Vec<_> = vec![0..3, 1..2].into_iter().map(IntoIterator::into_iter).map(|mut x| x.next_back()).collect(); println!("{:?}", v);
        let v: Option<std::vec::IntoIter<_>> = Some(vec![1, 2]).map(IntoIterator::into_iter); println!("{:?}", v.unwrap().rev().collect::<Vec<_>>());
        let f: fn(Vec<u8>) -> std::vec::IntoIter<u8> = IntoIterator::into_iter; println!("{:?}", f(vec![1, 2]).len());
        let v = vec![vec![1, 2], vec![3]].into_iter().flat_map(IntoIterator::into_iter).collect::<Vec<u8>>(); println!("{:?}", v);
    }
}

fn main() {
    u2::main();
    u3::main();
    u4::main();
    u5::main();
}
