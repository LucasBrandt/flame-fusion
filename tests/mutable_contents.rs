use std::collections::*;
use std::rc::Rc;
use std::cell::RefCell;
// generic containers over enums/numbers borrowed mutably
#[derive(Debug, Clone, PartialEq)] enum T { N, I(i64), S(String), L(Vec<T>), P(Box<T>, Box<T>) }
impl T { fn bump(&mut self) { match self { T::N => *self = T::I(0), T::I(n) if *n > 2 => *self = T::S(n.to_string()), T::I(n) => *n += 1, T::S(s) => s.push('!'), T::L(v) => { v.iter_mut().for_each(T::bump); v.push(T::N) } T::P(a, b) => { std::mem::swap(a, b); a.bump() } } } }
fn incr<'a>(it: impl Iterator<Item = &'a mut i32>) -> usize { let mut n = 0; for x in it { *x += 1; n += 1 } n }
fn longest<'a, C>(c: &'a C) -> Option<&'a String> where &'a C: IntoIterator<Item = &'a String> { c.into_iter().max_by_key(|s| s.len()) }
fn apply<K: Ord + Clone, V, F: FnMut(&K, &mut V)>(m: &mut BTreeMap<K, V>, mut f: F) { for (k, v) in m.iter_mut() { f(k, v) } }
fn total<I>(it: I) -> I::Item where I: IntoIterator, I::Item: std::ops::Add<Output = I::Item> + Default + Copy { it.into_iter().fold(Default::default(), |a, b| a + b) }
fn chunked<T: Clone>(v: &[T], n: usize) -> Vec<Vec<T>> { v.chunks(n).map(<[T]>::to_vec).collect() }
struct Cache<K, V, F: Fn(&K) -> V> { f: F, m: HashMap<K, V>, hits: u32 }
impl<K: std::hash::Hash + Eq + Clone, V, F: Fn(&K) -> V> Cache<K, V, F> { fn get(&mut self, k: K) -> &mut V { if self.m.contains_key(&k) { self.hits += 1 } let f = &self.f; self.m.entry(k).or_insert_with_key(|k| f(k)) } }
fn main() {
    let mut v = vec![T::N, T::I(3), T::S("a".into()), T::L(vec![T::I(1)]), T::P(Box::new(T::N), Box::new(T::I(9)))]; for _ in 0..2 { for t in &mut v { t.bump() } } println!("{v:?}");
    if let Some(T::L(l)) = v.iter_mut().find(|t| matches!(t, T::L(_))) { if let [.., T::I(x)] = l.as_mut_slice() { *x = -1 } l.retain(|t| *t != T::N); l[0] = T::I(7) } println!("{:?}", v[3]); let old = std::mem::replace(&mut v[0], T::N); println!("{old:?} {:?}", std::mem::take(&mut v).len());
    let mut a = [1, 2, 3]; let mut b = vec![4, 5]; let mut d: VecDeque<i32> = (6..9).collect(); let mut m: BTreeMap<&str, i32> = [("x", 1), ("y", 2)].into(); let mut o = Some(5);
    let n = incr(a.iter_mut().chain(b.iter_mut()).chain(d.iter_mut().rev().take(2)).chain(m.values_mut()).chain(o.iter_mut())); println!("{n} {a:?} {b:?} {d:?} {m:?} {o:?}"); println!("{}", incr(a.iter_mut().zip(b.iter_mut()).filter(|(x, y)| **x < **y).map(|(x, _)| x)) + incr(std::iter::once(&mut b[0]))); println!("{a:?} {b:?}");
    for (x, y) in a.iter_mut().zip(&b) { *x *= y } for w in a.chunks_mut(2) { w[0] = 0; w.reverse() } println!("{a:?}"); let (l, r) = a.split_at_mut(1); std::mem::swap(&mut l[0], &mut r[1]); println!("{a:?}");
    println!("{:?} {:?}", longest(&vec!["a".to_string(), "bcd".into()]), longest(&BTreeSet::from(["zz".to_string(), "y".into()]))); apply(&mut m, |k, v| *v += k.len() as i32); println!("{m:?} {} {}", total(vec![1.5, 2.5]), total(m.values().copied())); println!("{:?}", chunked(&["a", "b", "c"], 2));
    let mut c = Cache { f: |k: &String| k.len(), m: HashMap::new(), hits: 0 }; *c.get("abc".into()) += 10; println!("{}", c.get("abc".into())); println!("{}", c.get("z".into())); println!("{}", c.hits);
    let shared: Vec<Rc<RefCell<Vec<i32>>>> = { let r = Rc::new(RefCell::new(vec![1])); vec![r.clone(), r, Rc::new(RefCell::new(vec![]))] }; for (i, s) in shared.iter().enumerate() { s.borrow_mut().push(i as i32) } shared[2].borrow_mut().extend(shared[0].borrow().iter().map(|x| x * 10)); println!("{shared:?} {}", Rc::ptr_eq(&shared[0], &shared[1])); println!("{:?}", shared.iter().map(|s| s.borrow().iter().sum::<i32>()).collect::<Vec<_>>());
    let mut st: Vec<(usize, Option<Box<i32>>)> = vec![(1, None), (2, Some(Box::new(3)))]; for (i, s) in st.iter_mut() { *i *= 2; match s { Some(b) => **b += 1, s @ None => *s = Some(Box::new(0)) } } st.last_mut().unwrap().1.as_mut().map(|b| **b *= 2); println!("{st:?}"); let x = &mut st[0].0; *x = 100; let y = st.iter().map(|p| p.0).max().unwrap(); println!("{y}");
    let mut g: Vec<Vec<Option<char>>> = vec![vec![None; 3]; 2]; g[1][2] = Some('x'); if let Some(c) = &mut g[1][2] { *c = 'y' } for r in &mut g { for c in r { c.get_or_insert('.'); } } println!("{}", g.iter().flatten().map(|c| c.unwrap()).collect::<String>()); let t: Vec<String> = (0..3).map(|c| g.iter().map(|r| r[c].unwrap()).collect()).collect(); println!("{t:?}");
    let mut hs: HashSet<Vec<u8>> = HashSet::new(); hs.insert(vec![1]); println!("{} {}", hs.contains(&[1u8][..]), hs.contains(&vec![2])); let mut counts = [0usize; 26]; "hello".bytes().for_each(|b| counts[(b - b'a') as usize] += 1); println!("{:?}", counts.iter().enumerate().filter(|(_, &c)| c > 0).map(|(i, &c)| ((b'a' + i as u8) as char, c)).collect::<BTreeMap<_, _>>());
    let mut e = BTreeMap::new(); for w in ["a", "b", "a"] { match e.entry(w) { btree_map::Entry::Vacant(v) => { v.insert(1); } btree_map::Entry::Occupied(mut o) => { *o.get_mut() += 1; if *o.get() == 2 { let (k, n) = o.remove_entry(); println!("{k}{n}") } } } } println!("{e:?}"); let mut l: LinkedList<i32> = (1..4).collect(); for x in l.iter_mut() { *x *= *x } if let Some(x) = l.back_mut() { *x -= 1 } let mut tail = l.split_off(1); tail.push_front(0); l.append(&mut tail); println!("{l:?} {}", tail.is_empty());
}
