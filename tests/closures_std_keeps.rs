use std::cell::{LazyCell, OnceCell, RefCell}; use std::sync::{LazyLock, Once, OnceLock}; use std::fmt;
struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn sec(s: &str) { println!("-- {s}"); }

fn main() {
    sec("lazy"); { let d = D(1); let l = LazyCell::new(move || { println!("run {}", d.0); 5 }); println!("a {}", *l); println!("b {}", *l); }
    sec("lazy2"); { let d = D(2); let l = LazyCell::new(move || { println!("run {}", d.0); 5 }); println!("unused"); }
    sec("lock"); { let d = D(3); let l = LazyLock::new(move || { println!("run {}", d.0); 5 }); println!("a {}", *l); }
    sec("lock2"); { let d = D(4); let l: LazyLock<i32, _> = LazyLock::new(move || { println!("run {}", d.0); 5 }); println!("unused"); }
    sec("once"); { let d = D(5); let c = OnceCell::new(); c.get_or_init(move || { println!("{}", d.0); 1 }); println!("x"); let d = D(6); c.get_or_init(move || { println!("{}", d.0); 1 }); println!("y"); }
    sec("oncelock"); { let d = D(7); let c = OnceLock::new(); c.get_or_init(move || { println!("{}", d.0); 1 }); println!("x"); let o = Once::new(); let d = D(8); o.call_once(move || println!("{}", d.0)); let d = D(9); o.call_once(move || println!("{}", d.0)); println!("y"); }
    sec("thread"); { let d = D(10); let h = std::thread::spawn(move || { println!("{}", d.0); 3 }); println!("{}", h.join().unwrap()); }
    sec("scope"); { let d = D(11); std::thread::scope(|s| { s.spawn(move || { println!("{}", d.0); }).join().unwrap(); println!("in"); }); println!("out"); }
    sec("fmt"); { let d = D(12); let f = fmt::from_fn(move |f| write!(f, "<{}>", d.0)); println!("{f} {f:?}"); println!("x"); }
    sec("successors"); { let d = D(13); let it = std::iter::successors(Some(1), move |x| if *x < d.0 / 4 { Some(x + 1) } else { None }); println!("{:?}", it.collect::<Vec<_>>()); println!("x"); }
    sec("from_fn"); { let d = D(14); let mut n = 0; let it = std::iter::from_fn(move || { n += 1; let _d = &d; if n < 4 { Some(n) } else { None } }); println!("{:?}", it.take(2).collect::<Vec<_>>()); println!("x"); }
    sec("once_with"); { let d = D(15); let e = D(16); let mut it = std::iter::once_with(move || { drop(d); let _e = &e; 1 }); println!("{:?}", it.next()); println!("x"); println!("{:?}", it.next()); }
    sec("once_with2"); { let d = D(17); let it = std::iter::once_with(move || { drop(d); 1 }); println!("x"); drop(it); println!("y"); }
    sec("array"); { let d = D(18); let a: [i32; 2] = std::array::from_fn(move |i| i as i32 + d.0); println!("{a:?}"); let d = D(19); println!("{:?}", a.map(move |x| x + d.0)); }
    sec("sort"); { let d = D(20); let mut v = vec![3, 1, 2]; v.sort_by_key(move |x| x * d.0); println!("{v:?}"); let d = D(21); v.sort_by(move |a, b| { let _d = &d; b.cmp(a) }); println!("{v:?}"); let d = D(22); v.retain(move |x| *x > d.0 - 21); println!("{v:?}"); let d = D(23); println!("{:?}", v.iter().position(move |x| { let _d = &d; *x == 2 })); let d = D(24); println!("{:?}", v.binary_search_by(move |x| { let _d = &d; 2.cmp(x) })); }
    sec("refcell"); { let r = RefCell::new(1); let d = D(25); r.replace_with(move |x| *x + d.0); println!("{:?}", r); }
    sec("entry"); { let mut m = std::collections::BTreeMap::new(); let d = D(26); *m.entry(1).or_insert_with(move || { let _d = &d; 4 }) += 1; let d = D(27); m.entry(1).and_modify(move |x| *x += d.0).or_insert(2); println!("{m:?}"); let d = D(28); m.entry(2).or_insert_with(move || { let _d = &d; 4 }); println!("{m:?}"); }
    sec("sum"); { let d = D(29); println!("{}", (0..3).map(move |x| x + d.0).sum::<i32>()); let d = D(30); println!("{:?}", (0..3).fold(0, move |a, x| a + x + d.0)); let d = D(31); println!("{:?}", (0..3).try_fold(0, move |a, x| if x < d.0 { Some(a + x) } else { None })); let d = D(32); println!("{:?}", (0..3).scan(0, move |a, x| { *a += x + d.0; Some(*a) }).last()); }
    sec("str"); { let d = D(33); println!("{:?}", "a,b".split(move |c| { let _d = &d; c == ',' }).collect::<Vec<_>>()); let d = D(34); println!("{:?}", "a,b".find(move |c| { let _d = &d; c == ',' })); let d = D(35); println!("{:?}", "a,b".trim_start_matches(move |c| { let _d = &d; c == 'a' })); }
    sec("sort_unstable"); { let d = D(36); let mut v = vec![3, 1, 2]; v.sort_unstable_by_key(move |x| x * d.0); let d = D(37); v.dedup_by_key(move |x| *x / d.0); println!("{v:?}"); let d = D(38); println!("{}", v.partition_point(move |x| *x < d.0)); let d = D(39); let w: Vec<i32> = v.extract_if(.., move |x| *x < d.0).collect(); println!("{w:?}"); let d = D(40); v.resize_with(2, move || d.0); println!("{v:?}"); }
    sec("chunk"); { let v = [1, 1, 2]; let d = D(41); for c in v.chunk_by(move |a, b| { let _d = &d; a == b }) { println!("{c:?}"); } let d = D(42); for c in v.split(move |a| { let _d = &d; *a == 2 }) { println!("{c:?}"); } }
}
