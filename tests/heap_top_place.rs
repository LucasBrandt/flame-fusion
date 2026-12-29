// The top of a BinaryHeap, where references know their place.
use std::collections::BinaryHeap;
fn ks<T: Ord, I: Iterator<Item = T>>(mut iter: I, k: usize) -> Vec<T> { let mut heap = iter.by_ref().take(k).collect::<BinaryHeap<_>>(); iter.for_each(|i| { debug_assert_eq!(heap.len(), k); if *heap.peek().unwrap() > i { *heap.peek_mut().unwrap() = i; } }); heap.into_sorted_vec() }
fn main() { let q = [1, 2]; println!("{}", std::ptr::eq(&q[0], q.iter().next().unwrap())); println!("{:?}", ks([5, 2, 9, 1, 7].iter().cloned(), 2)); println!("{:?}", ks(["b".to_string(), "a".to_string(), "c".to_string()].into_iter(), 2)); println!("{:?}", ks([5i64, 2, 9, 1, 7].into_iter(), 3)); 
 let mut h = BinaryHeap::from(vec![1, 5, 3]); if let Some(mut t) = h.peek_mut() { if *t > 4 { *t = 0; } } println!("{:?}", h.into_sorted_vec()); }
