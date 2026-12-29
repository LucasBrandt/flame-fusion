// Corners of the runtime that once came out differently.
use std::collections::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::*;

fn said<T: std::fmt::Debug>(f: impl FnOnce() -> T) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(x) => println!("{x:?}"),
        Err(e) => println!("panicked: {}", e.downcast_ref::<&str>().map(|s| s.to_string()).or(e.downcast_ref::<String>().cloned()).unwrap()),
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    println!("{:?} {:?} {:?} {:8?}", 1e-4f32, 9.99e-5f32, 1e-4f64, -1e-4f32);
    for base in [0u32, 1, 2] {
        said(|| 0u32.ilog(base));
    }
    for n in [0.5, -0.5, 2.5, 2.0, 3.0, -3.0, -2.0, f64::INFINITY] {
        print!("{:?} {:?} ", f64::NEG_INFINITY.powf(n), f32::NEG_INFINITY.powf(n as f32));
    }
    println!();
    for s in ["99999999999x", "999x", "-99999999999x", "-x", "12.5", "256.", "-1", "+", "25é"] {
        println!("{:?} {:?} {:?}", s.parse::<i32>(), s.parse::<u8>(), i8::from_str_radix(s, 16));
    }
    said(|| i32::from_str_radix("", 99));
    let v = vec![1, 2, 3, 4, 5];
    said(|| v[4..=1].len());
    said(|| v[4..=2].len());
    said(|| v[2..=5].len());
    said(|| v[4..2].len());
    said(|| v.clone().drain(4..=1).count());
    said(|| "abc"[..=3].len());
    said(|| "abc"[1..=7].len());
    said(|| "abc"[..7].len());
    let mut nan = f64::NAN.to_string();
    nan.push('!');
    println!("{nan}");

    let mut m = BTreeMap::from([(1, 'a'), (2, 'b')]);
    println!("{:?} {:?}", m.first_entry(), BTreeMap::from([(1, 2)]).last_entry());
    println!("{:?}", m.entry(1));
    println!("{:?}", m.entry(3));
    println!("{:?}", m.entry(3).insert_entry('c'));
    let mut h = HashMap::from([(1, 'a')]);
    println!("{:?}", h.entry(1));
    if let hash_map::Entry::Occupied(e) = h.entry(1) {
        println!("{e:?}");
    }
    if let hash_map::Entry::Vacant(e) = h.entry(2) {
        println!("{e:?}");
    }

    let lock = Mutex::new(5);
    let guard = lock.lock().unwrap();
    println!("{lock:?} {:?}", lock.try_lock());
    drop(guard);
    println!("{lock:?} {:?}", lock.try_lock().map(|g| *g));

    let mut words = ["e", "b", "z", "a"].map(String::from);
    let part = &mut words[1..];
    let mut it = part.iter_mut();
    it.next();
    it.into_slice()[0] = "new".to_string();
    println!("{words:?}");

    println!("{:?} {:?}", 'ß'.to_uppercase().len(), 'ß'.to_uppercase().size_hint());
    println!("{:?}", vec![Some(1), None].into_iter().flatten().size_hint());
}
