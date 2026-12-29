use std::cell::UnsafeCell; use std::sync::*; use std::fs; use std::rc::Rc; use std::collections::*;
#[derive(Debug, Default)] struct S { a: UnsafeCell<i32>, b: Vec<UnsafeCell<u8>> }
fn main() {
  let s = S { a: 5.into(), b: vec![UnsafeCell::new(1)] }; println!("{s:?} {:#?} {:?}", s, S::default());
  unsafe { *s.a.get() += 1; println!("{}", *s.a.get()); }
  let f = std::env::temp_dir().join(format!("vl{}", std::process::id())); let a = fs::File::create(&f).unwrap(); let b = fs::File::open(&f).unwrap(); println!("{:?} {:?}", a.try_lock(), b.try_lock()); println!("{}", b.try_lock().unwrap_err()); a.unlock().unwrap(); println!("{:?}", b.try_lock_shared()); fs::remove_file(&f).unwrap();
  let m = Mutex::new(1); let _g = m.lock(); println!("{:>50}|{}", m.try_lock().unwrap_err(), m.try_lock().err().unwrap()); 
  let r = Arc::new(RwLock::new(1)); let r2 = r.clone(); let _ = std::thread::spawn(move || { let _g = r2.write().unwrap(); panic!() }).join();
  let x: Rc<str> = "ab".into(); let y: Rc<[i32]> = vec![1].into(); let z: Box<str> = "q".into(); let w: Arc<str> = String::from("r").into(); println!("{x:?} {y:?} {z:?} {w} {}", x.len());
  let mut h: HashMap<&str, i32> = HashMap::new(); println!("{:?}", h.entry("a")); println!("{:?}", h.entry("a").or_insert(1)); println!("{:?}", h.entry("a")); println!("{:?} {:?}", h.keys(), h.values()); 
  let mut b: BTreeMap<i32, i32> = BTreeMap::from([(1, 2), (3, 4)]); println!("{:?}", b.first_entry()); println!("{:?} {:?} {:?} {:?}", b.keys(), b.values(), b.range(1..2), b.last_key_value()); println!("{:?}", b.iter()); println!("{:?} {:#?}", b.entry(9), 1); println!("{:#?}", b.entry(1)); if let std::collections::btree_map::Entry::Occupied(o) = b.entry(3) { println!("{:?}", o.get()); }
  println!("{:?}", std::panic::catch_unwind(|| { let b = BTreeMap::from([(1, 2)]); b.range(5..1).count() }).is_err()); println!("{:?}", std::panic::catch_unwind(|| { let b = BTreeSet::from([1]); b.range((std::ops::Bound::Excluded(1), std::ops::Bound::Excluded(1))).count() }).is_err()); println!("{:?}", std::panic::catch_unwind(|| { let b = HashMap::from([(1, 2)]); b[&5] }).is_err()); println!("{:?}", std::panic::catch_unwind(|| { let b = BTreeMap::from([(1, 2)]); b[&5] }).is_err()); println!("{:?}", std::panic::catch_unwind(|| { let b = VecDeque::from([1]); b[5] }).is_err());
}
