use std::collections::*;
fn main() {
  let mut m: BTreeMap<i32, char> = [(1, 'a'), (2, 'b')].into();
  println!("{:?} {:?} {:?}", m.iter(), m.keys(), m.values()); println!("{:?}", m.iter_mut()); println!("{:?}", m.values_mut()); println!("{:?} {:?}", m.range(1..), m.range(..0));  println!("{:?}", m.range_mut(1..));
  let mut i = m.iter(); i.next(); println!("{i:?}"); println!("{:#?}", m.iter());
  println!("{:?} {:?} {:?}", m.clone().into_iter(), m.clone().into_keys(), m.into_values());
  let s: BTreeSet<i32> = [1, 2, 3].into(); 
  println!("{:?} {:?} {:?}", s.iter(), s.clone().into_iter(), s.range(2..));    
  let h: HashMap<i32, i32> = [(1, 2)].into(); println!("{:?} {:?} {:?} {:?}", h.iter(), h.keys(), h.values(), h.clone().into_iter()); println!("{:?} {:?}", h.clone().into_keys(), h.into_values());
  let mut h: HashMap<i32, i32> = [(1, 2)].into(); println!("{:?}", h.iter_mut()); println!("{:?}", h.values_mut()); println!("{:?}", h.drain());
  let mut h: HashSet<i32> = [1].into(); println!("{:?} {:?}", h.iter(), h.clone().into_iter()); println!("{:?}", h.drain()); 
  let mut d: VecDeque<i32> = [1, 2].into(); println!("{:?}", d.clone().into_iter()); d.push_back(3); 
  let mut l: LinkedList<i32> = [1, 2].into(); println!("{:?} {:?}", l.iter(), l.clone().into_iter()); println!("{:?}", l.iter_mut());
  let mut b: BinaryHeap<i32> = [1, 2].into(); println!("{:?} {:?}", b.iter(), b.clone().into_iter());
}
