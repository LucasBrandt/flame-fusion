use std::collections::*; use std::rc::Rc;
#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0) } } impl Clone for D { fn clone(&self) -> D { println!("  clone {}", self.0); D(self.0 + 100) } }
#[derive(Debug, PartialEq)] enum E { A, B(i32) } impl Clone for E { fn clone(&self) -> E { println!("  eclone"); match self { E::A => E::B(1), _ => E::A } } }
fn g<T: Clone>(a: &mut T, b: &T) { a.clone_from(b) }
fn main() {
 let mut o = Some(D(1)); println!("some"); o.clone_from(&Some(D(2))); println!("none"); o.clone_from(&None); println!("some"); o.clone_from(&Some(D(3))); println!("{o:?}"); g(&mut o, &Some(D(4)));
 let mut c = Rc::new(D(1)); println!("rc"); c.clone_from(&Rc::new(D(2))); println!("{c:?}"); g(&mut c, &Rc::new(D(3)));
 let mut m = HashMap::from([(1, D(1))]); println!("map"); m.clone_from(&HashMap::from([(1, D(2))])); println!("{m:?}"); g(&mut m, &HashMap::new());
 let mut m = BTreeMap::from([(1, D(1))]); println!("bmap"); m.clone_from(&BTreeMap::from([(1, D(2))])); println!("{m:?}");
 let mut v = vec![D(1), D(2)]; println!("vec"); v.clone_from(&vec![D(2)]); println!("{v:?}"); g(&mut v, &vec![D(5), D(6)]);
 let mut v = VecDeque::from([D(1), D(2)]); println!("dq"); v.clone_from(&VecDeque::from([D(2)])); println!("{v:?}"); g(&mut v, &VecDeque::from([D(5), D(6)]));
 let mut v = LinkedList::from([D(1), D(2)]); println!("ll"); v.clone_from(&LinkedList::from([D(2)])); println!("{v:?}");
 let mut d = D(1); println!("d"); d.clone_from(&D(2)); g(&mut d, &D(3)); println!("{d:?}"); let mut t = (D(1), 1); t.clone_from(&(D(2), 2)); println!("{t:?}");
 let mut e = E::A; println!("e"); e.clone_from(&E::A); println!("{e:?} {:?} {:?}", E::A.clone(), vec![E::A, E::B(2)].clone()); println!("{:?}", vec![E::A; 3]); println!("{:?}", [E::A].iter().cloned().collect::<Vec<_>>());
 let mut n = 5; n.clone_from(&6); let mut s = String::from("a"); s.clone_from(&"bc".to_string()); println!("{n} {s}"); let mut b = Box::new(D(1)); println!("box"); b.clone_from(&Box::new(D(2))); println!("end");
}
