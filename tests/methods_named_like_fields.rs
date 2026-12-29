// Methods of enums that are called what a field of a variant is.
#[derive(Clone, Debug)] enum R { In { len: u8, size: u8 }, H(String) }
impl R { fn len(&self) -> usize { match self { R::H(s) => s.len(), R::In { len, .. } => *len as usize * 10 } } }
trait T { fn size(&self) -> u32; } impl T for R { fn size(&self) -> u32 { match self { R::In { size, .. } => *size as u32 + 100, _ => 0 } } }
fn main() { let mut r = R::In { len: 1, size: 2 }; println!("{} {} {:?}", r.len(), r.size(), r); if let R::In { len, size } = &mut r { *len += 1; *size += 1; } println!("{} {} {:?} {}", r.len(), r.size(), r.clone(), R::H("abc".into()).len()); if let R::In { len: ref x, .. } = r { println!("{}", x); } if let R::In { len, .. } = r { println!("{}", len); } }
