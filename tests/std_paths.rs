#![allow(invalid_atomic_ordering, arithmetic_overflow, unconditional_panic, deprecated)]
use std::panic::{catch_unwind, AssertUnwindSafe};
macro_rules! p { ($($e:expr),* $(,)?) => { $( match catch_unwind(AssertUnwindSafe(|| $e)) { Ok(x) => println!("{} = {:?}", stringify!($e).split_whitespace().collect::<String>(), x), Err(_) => println!("{} panicked", stringify!($e).split_whitespace().collect::<String>()) } )* } }
use std::path::*; use std::ffi::OsStr; use std::collections::HashSet;
fn main() {
 for s in ["", "/", "//", "a", "a/", "/a", "a/b", "/a/b/", "a//b", "a/./b", "./a", ".", "..", "../a", "a/..", "/..", "a.txt", ".hidden", "a.tar.gz", "a.", ".a.b", "..", "a/b.c/", "///x", "/./a", "a/.", "é.ü", "a b", "...", "..a", "/a/../b"] {
  let q = Path::new(s);
  println!("--- {s:?} {q:?} {}", q.display());
  p!(q.components().collect::<Vec<_>>(), q.components().rev().collect::<Vec<_>>(), q.iter().collect::<Vec<_>>(), q.parent(), q.file_name(), q.file_stem(), q.extension(), q.file_prefix(), q.is_absolute(), q.has_root(), q.join("x"), q.join("/x"), q.join(""), q.with_extension("rs"), q.with_extension(""), q.with_file_name("zz"), q.with_added_extension("bak"), q.starts_with("a"), q.starts_with("/"), q.ends_with("b"), q.ends_with(""), q.strip_prefix("a"), q.strip_prefix("/"), q.strip_prefix(""), q.ancestors().collect::<Vec<_>>(), q.to_path_buf(), q.components().as_path(), q == Path::new("a/b"), q.cmp(Path::new("a/b")), q.components().next(), q.to_str(), q.as_os_str().len());
  let mut b = q.to_path_buf(); p!(b.pop()); println!("{b:?}"); b.push("n"); println!("{b:?}"); p!(b.set_extension("e")); println!("{b:?}"); b.set_file_name("f.g"); println!("{b:?}"); p!(b.set_extension("")); println!("{b:?}");
 }
 p!(Path::new("a/b/").strip_prefix("c").unwrap_err(), Path::new("a").with_extension("b/c"), HashSet::from([PathBuf::from("a/b"), PathBuf::from("a//b"), PathBuf::from("a/b/")]).len(), ["a", "b", "c"].iter().collect::<PathBuf>(), PathBuf::from("a") < PathBuf::from("a/b"), Path::new("a-b") < Path::new("a/b"), OsStr::new("x").to_ascii_uppercase(), OsStr::new("a\n\"é"), Path::new("a\n'\"é"), Component::RootDir.as_os_str(), Path::new("/a").components().next().unwrap(), Path::new("a").canonicalize().is_err(), Path::new("/tmp/../tmp").exists(), Path::new("").exists(), std::path::absolute("/a/./b//c/../d").unwrap(), MAIN_SEPARATOR, is_separator('/'), Path::new("C:\\a").components().count());
 println!("{}", Path::new("a/b/").strip_prefix("c").unwrap_err()); println!("{:>8}|{:<6}|{:?}", Path::new("ab").display(), Path::new("ab").display(), Path::new("a\"b").display());
}
