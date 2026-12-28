use std::panic::catch_unwind; use std::collections::*;
fn t<R: std::fmt::Debug>(n: &str, f: impl FnOnce() -> R + std::panic::UnwindSafe) { match catch_unwind(f) { Ok(r) => println!("{n} ok {r:?}"), Err(e) => println!("{n} panic {:?} {:?}", e.downcast_ref::<String>(), e.downcast_ref::<&str>()) } }
fn main() {
 t("wc", || Vec::<i32>::with_capacity(usize::MAX).len());
 t("wc64", || Vec::<u64>::with_capacity(isize::MAX as usize / 8 + 1).len());
 t("wcz", || Vec::<()>::with_capacity(usize::MAX).capacity());
 t("rs", || { let mut v = vec![1i32]; v.reserve(usize::MAX); v });
 t("rs2", || { let mut v = vec![1i32]; v.reserve(usize::MAX-1); v });
 t("rse", || { let mut v = vec![1i32]; v.reserve_exact(usize::MAX/2); v });
 t("rsz", || { let mut v = vec![()]; v.reserve(usize::MAX); v });
 t("rsz1", || { let mut v = vec![()]; v.reserve(usize::MAX-1); v });
 t("try", || { let mut v = vec![1i32]; v.try_reserve(usize::MAX).is_err() });
 t("trym", || { let mut v = vec![1i32]; v.try_reserve(usize::MAX).unwrap_err().to_string() });
 t("st", || String::with_capacity(usize::MAX).len());
 t("sr", || { let mut v = String::from("a"); v.reserve(usize::MAX); v });
 t("sre", || { let mut v = String::from("a"); v.reserve_exact(usize::MAX); v });
 t("strep", || "ab".repeat(usize::MAX));
 t("slrep", || [1,2].repeat(usize::MAX));
 t("dq", || VecDeque::<i32>::with_capacity(usize::MAX).len());
 t("dr", || { let mut v = VecDeque::from([1i32]); v.reserve(usize::MAX); v });
 t("dr2", || { let mut v = VecDeque::from([1i32]); v.reserve(usize::MAX/2); v });
 t("dre", || { let mut v = VecDeque::from([1i32]); v.reserve_exact(usize::MAX); v });
 t("dtr", || { let mut v = VecDeque::from([1i32]); v.try_reserve(usize::MAX).unwrap_err().to_string() });
 t("hm", || HashMap::<i32,i32>::with_capacity(usize::MAX).len());
 t("hr", || { let mut v = HashMap::from([(1,1)]); v.reserve(usize::MAX); v });
 t("htr", || { let mut v = HashMap::from([(1,1)]); v.try_reserve(usize::MAX).unwrap_err().to_string() });
 t("hs", || HashSet::<i32>::with_capacity(usize::MAX).len());
 t("hsr", || { let mut v = HashSet::from([1]); v.reserve(usize::MAX); v });
 t("bh", || BinaryHeap::<i32>::with_capacity(usize::MAX).len());
 t("bhr", || { let mut v = BinaryHeap::from([1]); v.reserve(usize::MAX); v.len() });
 t("ve", || vec![0u16; usize::MAX].len());
 t("os", || std::ffi::OsString::with_capacity(usize::MAX).len());
 t("res", || { let mut v = vec![1u8]; v.resize(usize::MAX, 0); v.len() });
 t("resw", || { let mut v = vec![1u8]; v.resize_with(usize::MAX, || 0); v.len() });
 t("coll", || (0..usize::MAX).map(|x| x as u32).collect::<Vec<_>>().len());
 t("ext", || { let mut v = vec![1u32]; v.extend((0..usize::MAX).map(|x| x as u32)); v.len() });
 t("rin", || std::iter::repeat(1).take(usize::MAX).collect::<Vec<i32>>().len());
}
