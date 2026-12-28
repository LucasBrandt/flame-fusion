use std::collections::*;
use std::cell::Cell;
fn twice<F: FnMut() -> i32 + Clone>(mut f: F) -> (i32, i32, i32) { let mut g = f.clone(); (f(), f(), g()) }
fn main() {
    let mut c = 0;
    let mut f = move || { c += 1; c };
    let mut g = f.clone();
    println!("{} {} {} {}", f(), f(), g(), c);
    println!("{:?}", twice(move || { c += 5; c }));
    let mut h = f; // Copy closure
    println!("{} {}", h(), f());
    let mut n = 0;
    let it = (0..5).map(move |x| { n += x; n });
    let a: Vec<_> = it.clone().collect(); let b: Vec<_> = it.collect(); println!("{a:?} {b:?}");
    let mut k = 0;
    let s = std::iter::from_fn(move || { k += 1; (k < 4).then_some(k) });
    let mut s2 = s.clone(); s2.next();
    println!("{:?} {:?}", s.clone().collect::<Vec<_>>(), s2.collect::<Vec<_>>()); println!("{:?}", s.count());
    let sc = (1..5).scan(1, |a, x| { *a *= x; Some(*a) }); println!("{:?} {:?}", sc.clone().collect::<Vec<_>>(), sc.collect::<Vec<_>>());
    let mut v = vec![1]; let mut p = move |x| { v.push(x); v.len() }; let mut q = p.clone(); println!("{} {} {}", p(1), p(2), q(3));
    let r = Cell::new(1); let e = || { r.set(r.get() + 1); r.get() }; let e2 = e.clone(); println!("{} {}", e(), e2());
    let cy = [1, 2, 3].iter().map({ let mut t = 0; move |x| { t += x; t } }).cycle().take(7).collect::<Vec<_>>(); println!("{cy:?}");
    let mut pk = "ab cd".chars().peekable(); pk.peek(); let pk2 = pk.clone(); pk.next(); println!("{} {}", pk.collect::<String>(), pk2.collect::<String>());
    let mut z = [3, 1, 2].into_iter().zip("abc".chars()).skip(1); let z2 = z.clone(); z.next(); println!("{:?} {:?}", z.collect::<Vec<_>>(), z2.collect::<Vec<_>>());
    let mut fl = vec![vec![1, 2], vec![3]].into_iter().flatten(); fl.next(); let f2 = fl.clone(); fl.next(); println!("{:?} {:?}", fl.collect::<Vec<_>>(), f2.collect::<Vec<_>>());
    // set operations
    let a: BTreeSet<i32> = (0..10).collect(); let b: BTreeSet<i32> = (5..15).collect();
    println!("{:?} {:?} {:?} {:?}", a.union(&b).size_hint(), a.intersection(&b).size_hint(), a.difference(&b).size_hint(), a.symmetric_difference(&b).size_hint());
    println!("{:?}", (&a - &b).iter().chain(&(&a & &b)).chain((&a | &b).iter()).chain((&a ^ &b).iter()).sum::<i32>());
    let a: HashSet<i32> = (0..10).collect(); let b: HashSet<i32> = (5..15).collect();
    println!("{:?} {:?} {:?} {:?}", a.union(&b).size_hint(), a.intersection(&b).size_hint(), a.difference(&b).size_hint(), a.symmetric_difference(&b).size_hint());
    println!("{:?} {:?} {:?} {:?}", a.is_disjoint(&b), a.is_subset(&b), a == (0..10).rev().collect(), a.union(&b).count());
    let mut r = 0..=3; for x in r.by_ref() { if x == 1 { break } } println!("{r:?}"); for _ in r.by_ref() {} println!("{r:?} {}", r.is_empty()); 
    let mut r = 0..=3; r.nth(9); println!("{r:?}"); let mut r = 0..=3; r.next_back(); r.nth_back(1); println!("{r:?} {:?}", r.clone().count());
}
trait Len { fn len(&self) -> usize; } impl Len for std::ops::RangeInclusive<i32> { fn len(&self) -> usize { self.clone().count() } }
