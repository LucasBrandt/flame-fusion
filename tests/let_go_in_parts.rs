use std::sync::mpsc::*; use std::thread; use std::sync::*;
struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let (tx, rx) = channel::<Option<u8>>(); { let t2 = tx.clone(); t2.send(Some(1)).unwrap(); } drop(tx); println!("{:?}", rx.iter().collect::<Vec<_>>());
    let (tx, rx) = channel::<Vec<u8>>(); for i in 0..3 { let tx = tx.clone(); thread::spawn(move || tx.send(vec![i]).unwrap()); } drop(tx); println!("{}", rx.iter().count());
    let (tx, rx) = sync_channel::<&D>(3); let d: &'static D = Box::leak(Box::new(D(1))); { let t = (tx, 5); t.0.send(d).unwrap(); } println!("{}", rx.iter().count());
    let (tx, rx) = channel::<(Option<u8>, D)>(); { let o = Some(tx); o.as_ref().unwrap().send((None, D(2))).unwrap(); } for (a, d) in rx { println!("{a:?} {}", d.0); }
    let h: thread::JoinHandle<Option<i32>> = thread::spawn(|| Some(1)); drop(h);
    let m = Arc::new(Mutex::new((vec![1u8; 5], D(3)))); { let g = m.lock().unwrap(); println!("{}", g.0.len()); } println!("{}", m.try_lock().is_ok()); { let g: Result<MutexGuard<(Vec<u8>, D)>, String> = Ok(m.lock().unwrap()); println!("{}", g.is_ok()); } println!("{}", m.try_lock().is_ok()); drop(m);
    let r: std::cmp::Reverse<(Vec<u8>, D)> = std::cmp::Reverse((vec![1], D(4))); drop(r); let l = std::cell::LazyCell::new(|| (vec![1u8], D(5))); println!("{}", l.0.len()); drop(l); let o = std::cell::OnceCell::new(); let _ = o.set((vec![1u8], D(6))); drop(o); let c = std::rc::Rc::new((vec![1u8], D(7))); let w = std::rc::Rc::downgrade(&c); drop(c); println!("{}", w.upgrade().is_none());
    let e: Result<&[u8], D> = Err(D(8)); drop(e); let x: (Vec<u8>, Option<D>, &D) = (vec![], Some(D(9)), d); drop(x); let b: Box<(Vec<u8>, D)> = Box::new((vec![], D(10))); drop(b); let f: Box<dyn Fn() -> usize> = { let v = (vec![1u8], D(11)); Box::new(move || v.0.len()) }; println!("{}", f()); drop(f); let mut hm = std::collections::HashMap::new(); hm.insert(1, (vec![1u8], D(12))); drop(hm); let mut it = vec![(vec![1u8], D(13)), (vec![], D(14))].into_iter(); it.next(); drop(it); let cell = std::cell::RefCell::new((vec![1u8], D(15))); drop(cell); println!("end");
}
