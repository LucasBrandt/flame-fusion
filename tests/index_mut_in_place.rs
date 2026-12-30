// `*list.index_mut(i) = x`: the call is a place.
use std::ops::{Index, IndexMut};
fn main() {
    let mut n = vec!["a".to_string(), "b".to_string()];
    *n.index_mut(0) = "c".to_string();
    n.index_mut(1).push('d');
    let k = n.index_mut(1); *k = "e".to_string();
    println!("{:?}", n);
    let mut m = vec![1, 2]; *m.index_mut(0) = 5; *m.index_mut(1) += 5; let k = m.index_mut(1); *k += 1; println!("{m:?}");
    let mut m = vec![Some(1), None]; *m.index_mut(0) = None; m.index_mut(1).insert(3); println!("{m:?}");
}
