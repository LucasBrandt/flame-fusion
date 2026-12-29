use std::path::*; use std::ffi::*; use std::collections::HashSet; use std::hash::*; use std::borrow::Cow;
fn h<T: Hash>(t: T) -> u64 { let mut s = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut s); s.finish() }
fn main() { let b = PathBuf::from("x"); let p = Path::new("x"); let s = String::from("x"); let o = OsString::from("x");
 println!("{} {} {} {}", p == "x", "x" == p, p == &s, &s == p); println!("{} {} {} {}", &b == "x", "x" == &b, b == s, s == b); println!("{} {} {}", b == p, p == b, *p == *"x"); println!("{} {} {}", b == o, o == b, p == o);
 println!("{} {} {}", o == "x", *"x" == o, o == *OsStr::new("x")); println!("{:?}", b.partial_cmp(p)); println!("{}", b < Path::new("y")); println!("{}", Cow::from(p) == p);
 println!("{} {} {}", h(p), h(Path::new("a/b//c/./d/")), h(&b)); println!("{}", h(Path::new("a/b")) == h(Path::new("a//b/"))); println!("{} {} {}", h(OsStr::new("a")), h(PathBuf::from("/a")), h(Path::new("./a/./..")));  println!("{} {}", h(Path::new("")), h(Path::new("aß/é"))); }
