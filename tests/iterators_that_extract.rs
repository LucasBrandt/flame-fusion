// `{:?}` of what `extract_if` returns: what is ahead, without asking the closure.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList};

fn main() {
    let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let mut odd = v.extract_if(1..5, |x| *x % 2 != 0);
    println!("{odd:?}");
    println!("{:?}", odd.next());
    println!("{odd:?} {:?}", odd.size_hint());
    println!("{odd:#?}");
    let two = (odd.next(), odd.next());
    println!("{odd:?} {two:?}");
    drop(odd);
    println!("{v:?}");
    let mut words = vec!["a".to_string(), "bb".to_string()];
    println!("{:?}", words.extract_if(.., |w| w.len() > 1));
    println!("{:?}", words);

    let mut l = LinkedList::from([1, 2, 3]);
    let mut some = l.extract_if(|x| *x == 2);
    println!("{some:?}");
    println!("{:?}", some.next());
    println!("{some:?}");
    println!("{:?}", some.next());
    println!("{some:?}");

    let mut m = BTreeMap::from([(1, 'a'), (2, 'b'), (3, 'c'), (4, 'd')]);
    let mut some = m.extract_if(2..4, |k, _| *k == 2);
    println!("{some:?}");
    println!("{:?}", some.next());
    println!("{some:?}");
    println!("{:?}", some.next());
    println!("{some:?}");
    println!("{:?}", m.extract_if(9.., |_, _| true));

    let mut s = BTreeSet::from([1, 2, 3]);
    let mut some = s.extract_if(.., |x| *x > 1);
    println!("{some:?}");
    println!("{:?}", some.next());
    println!("{some:#?}");
    println!("{:?}", HashMap::from([(1, 2)]).extract_if(|_, _| true));
    println!("{:?}", HashSet::from([1]).extract_if(|_| true));
}
