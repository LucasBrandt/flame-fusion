// Collections that take over the memory of others.

mod part_q {
use std::collections::VecDeque;
pub fn main() {
    let mut v: VecDeque<u16> = VecDeque::with_capacity(6); for i in 0..6 { v.push_back(i); } v.pop_front(); v.pop_front(); v.push_back(6); let at = &v[0] as *const u16;
    println!("{:?} {}", v.as_slices(), v.capacity());
    let mut it = v.into_iter(); it.next(); it.next_back(); let mut w: VecDeque<u16> = it.collect(); println!("{:?} {} {}", w.as_slices(), w.capacity(), w.iter().next().unwrap() as *const u16 == at.wrapping_add(1));
    w.push_back(9); w.push_back(10); w.push_back(11); println!("{:?} {}", w.as_slices(), w.capacity()); w.push_back(12); println!("{:?} {}", w.as_slices(), w.capacity());
    let x: Vec<u16> = w.into_iter().collect(); println!("{x:?} {}", x.capacity());
    let mut i = x.into_iter(); i.next(); i.next(); let mut d: VecDeque<_> = i.collect(); println!("{}", d.capacity()); d.push_front(1); d.push_front(2); d.push_front(3); println!("{:?}", d.as_slices());
    let e: VecDeque<u32> = VecDeque::from([1, 2, 3]).into_iter().map(|x| x * 2).collect(); println!("{} {e:?}", e.capacity());
}
}

mod part_r {
use std::collections::*;
pub fn main() {
    let mut h: BinaryHeap<u8> = BinaryHeap::with_capacity(20); h.extend([3, 1, 4, 1, 5]); let p = h.peek().unwrap() as *const u8; println!("{}", p == h.iter().next().unwrap() as *const u8);
    let mut i = h.into_iter(); i.next(); i.next(); i.next(); i.next(); let v: Vec<u8> = i.collect(); println!("{v:?} {} {}", v.capacity(), v.as_ptr() == p);
    let h = BinaryHeap::from(vec![2, 7, 1]); let v: Vec<i64> = h.into_iter().map(|x: i32| x as i64).collect(); println!("{v:?} {}", v.capacity());
    let h = BinaryHeap::from(vec![2u64, 7, 1]); let v: VecDeque<u32> = h.into_iter().map(|x| x as u32).collect(); println!("{v:?} {}", v.capacity());
    let v: Vec<u32> = { let mut v = Vec::with_capacity(100); v.push(1); v }.into_iter().collect(); println!("{}", v.capacity());
    let h: BinaryHeap<u32> = { let mut v = Vec::with_capacity(100); v.push(1); v }.into_iter().collect(); println!("{} {:?}", h.capacity(), h.into_vec().capacity());
}
}

fn main() {
    part_q::main();
    part_r::main();
}
