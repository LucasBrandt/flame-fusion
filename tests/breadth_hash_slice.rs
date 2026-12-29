use std::hash::{Hash, Hasher, DefaultHasher};
struct U(String, Option<String>);
impl U { fn path(&self) -> &str { &self.0 } }
impl Hash for U { fn hash<H: Hasher>(&self, s: &mut H) { Hash::hash_slice(self.path().as_bytes(), s); if let Some(q) = &self.1 { b'?'.hash(s); Hash::hash_slice(q.as_bytes(), s); } u32::hash_slice(&[1, 2].map(|x| x + 1), s); } }
fn main() { let mut h = DefaultHasher::new(); U("abc".into(), Some("d".into())).hash(&mut h); println!("{:x}", h.finish()); }
