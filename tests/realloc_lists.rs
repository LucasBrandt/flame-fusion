use std::alloc::{realloc, Layout}; use std::mem::forget;
fn main() { unsafe {
  let mut v: Vec<u32> = Vec::with_capacity(3); v.extend([1, 2, 3]); let c = v.capacity(); let p = v.as_mut_ptr(); forget(v);
  let q = realloc(p as *mut u8, Layout::array::<u32>(c).unwrap(), 24) as *mut u32; for i in 3..6 { q.add(i).write(i as u32 * 10); } let mut w = Vec::from_raw_parts(q, 6, 6); println!("{:?} {} {}", w, w.as_ptr() == q, w.capacity()); w[0] = 7; println!("{}", *q); forget(w);
  let r = realloc(q as *mut u8, Layout::array::<u32>(6).unwrap(), 8) as *mut u32; let x = Vec::from_raw_parts(r, 2, 2); println!("{:?} {}", x, x.capacity());
  let mut s = String::with_capacity(2); s.push_str("ab"); let c = s.capacity(); let p = s.as_mut_ptr(); forget(s); let q = realloc(p, Layout::array::<u8>(c).unwrap(), 5); for (i, b) in b"cde".iter().enumerate() { q.add(2 + i).write(*b); } let t = String::from_raw_parts(q, 5, 5); println!("{} {}", t, t.as_ptr() == q as *const u8); println!("{:?}", std::slice::from_raw_parts(q, 5)); drop(t);
} }
