use std::borrow::Cow;
fn main() { let b = vec![97u8, 98]; if let Cow::Borrowed(u) = String::from_utf8_lossy(&b) { let r: *const [u8] = u.as_bytes(); println!("{} {}", std::ptr::eq(r, &*b), u); }
 let s = String::from("héy"); let p: *const [u8] = s.as_bytes(); println!("{} {}", std::ptr::eq(p, s.as_bytes()), std::ptr::eq(p, s[1..].as_bytes())); let t = std::str::from_utf8(&b).unwrap(); println!("{}", std::ptr::eq(t.as_bytes(), &b[..])); println!("{:?}", String::from_utf8_lossy(&[65, 255])); println!("{}", p.len()); }
