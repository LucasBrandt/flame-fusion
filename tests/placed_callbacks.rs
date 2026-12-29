// Somebody looks at the address of a number, and the library still calls back with numbers.
use std::cmp::Reverse;
fn addr<T>(x: &T) -> usize { x as *const T as usize }
fn main() {
    let mut v = vec![3, 1, 2, 5, 4, 1];
    println!("{}", addr(&v[1]) - addr(&v[0]));
    v.sort_unstable_by_key(|&e| Reverse(e)); println!("{:?}", v);
    v.sort_by_key(|&e| e); println!("{:?}", v);
    v.sort_by_cached_key(|&e| Reverse(e)); println!("{:?}", v);
    v.sort_by(|a, b| { assert_ne!(addr(a), addr(b)); a.cmp(b) }); println!("{:?}", v);
    v.sort_unstable_by(|&a, &b| b.cmp(&a)); println!("{:?}", v);
    println!("{:?}", v.binary_search_by(|&e| 3.cmp(&e)));
    println!("{:?}", v.binary_search_by_key(&2, |&e| 6 - e));
    println!("{}", v.partition_point(|&e| e > 2));
    v.retain(|&e| e != 3); println!("{:?}", v);
    println!("{:?} {:?}", v.iter().max_by_key(|&&e| e), v.iter().min_by(|&&a, &&b| a.cmp(&b)));
    println!("{:?}", v.iter().filter(|&&e| e > 1).map(|&e| e).collect::<Vec<_>>());
    println!("{:?}", v.iter().position(|&e| e == 2));
    v.dedup_by_key(|&mut e| e / 2); println!("{:?}", v);
    println!("{}", v.is_sorted_by_key(|&e| Reverse(e)));
    println!("{}", v.is_sorted_by(|&a, &b| a >= b));
    println!("{:?}", v.split(|&e| e == 2).map(|s| s.len()).collect::<Vec<_>>());
    println!("{:?}", v.chunk_by(|&a, &b| a == b + 1).map(|s| s.len()).collect::<Vec<_>>());
    v.select_nth_unstable_by_key(0, |&e| e); println!("{}", v[0]);
    println!("{:?}", Some(4).filter(|&e| e > 3).is_some_and(|e| e == 4));
    println!("{:?}", Some(4).as_ref().map(|&e| e + 1));
    let mut m = std::collections::BTreeMap::from([(1, 2), (3, 4)]); m.retain(|&k, &mut v| k + v > 3); println!("{:?}", m);
    let mut h = std::collections::HashSet::from([1, 2]); h.retain(|&k| k > 1); println!("{:?}", h);
    let mut d = std::collections::VecDeque::from([3, 1, 2]); d.retain(|&k| k > 1); d.make_contiguous().sort_by_key(|&e| e); println!("{:?} {}", d, d.partition_point(|&e| e < 3));
}
