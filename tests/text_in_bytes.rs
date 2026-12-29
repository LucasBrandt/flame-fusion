// Text made from bytes lies where the bytes do.
fn main() { const R: &[u8] = b"GET /"; let e = unsafe { R.as_ptr().add(R.len()) }; let m = std::str::from_utf8(&R[..3]).unwrap(); println!("{} {} {}", R.as_ptr() <= m.as_ptr(), m.as_ptr() <= e, R.as_ptr() == m.as_ptr());
  let k = unsafe { std::str::from_utf8_unchecked(&R[1..3]) }; println!("{}", unsafe { k.as_ptr().offset_from(R.as_ptr()) }); let v = vec![1u8, 65, 66]; let s = std::str::from_utf8(&v[1..]).unwrap(); println!("{} {}", unsafe { s.as_ptr().offset_from(v.as_ptr()) }, s.as_bytes().as_ptr() == s.as_ptr()); }
