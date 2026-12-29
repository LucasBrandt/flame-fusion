// What one part of a program makes the compiler do differently must not show in the others: a loud order
// next to quiet maps, printed iterators next to folded ranges, drops next to lists that grow.
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::*;
thread_local!(static N: Cell<i32> = Cell::new(0));
struct Loud(i32);
impl PartialEq for Loud { fn eq(&self, o: &Loud) -> bool { self.0 == o.0 } }
impl Eq for Loud {}
impl PartialOrd for Loud { fn partial_cmp(&self, o: &Loud) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Loud { fn cmp(&self, o: &Loud) -> Ordering { N.with(|n| n.set(n.get() + 1)); self.0.cmp(&o.0) } }

fn main() {
    let l: BTreeSet<Loud> = (0..20).map(Loud).collect();
    println!("{} {}", l.contains(&Loud(7)), N.with(|n| n.get()));

    let mut m: BTreeMap<i32, i32> = (0..40).map(|i| (i, i * i)).collect();
    let mut high = m.split_off(&20);
    m.insert(50, 1);
    high.insert(7, 2);
    println!("{:?} {:?}", m.range(15..).collect::<Vec<_>>(), high.range(..22).collect::<Vec<_>>());
    m.append(&mut high);
    m.retain(|k, _| k % 7 == 0);
    println!("{m:?} {}", high.len());
    println!("{:?}", m.pop_last());
    println!("{:?}", m.first_entry());
    println!("{:?}", m.range(8..30).next_back());
    let mut s: BTreeSet<char> = ('a'..='z').collect();
    let t = s.split_off(&'n');
    println!("{:?} {:?}", s.last(), t.first());
    println!("{:?}", s.insert('x'));
    println!("{s:?}");

    println!("{:?}", [1, 2].iter().map(|x| x + 1).collect::<Vec<_>>().iter());
    println!("{} {:?}", ('a'..='e').collect::<String>(), ('\u{d7ff}'..='\u{e000}').fold(0, |a, c| a + c as u32));
    let mut h: HashMap<String, i32> = HashMap::new();
    h.insert("key".to_string(), 1);
    for (mut k, v) in h.clone() { k.push('!'); println!("{k} {v}"); }
    println!("{:?}", h.into_iter().map(|(mut k, _)| { k.insert(0, '<'); k }).collect::<Vec<_>>());
}
