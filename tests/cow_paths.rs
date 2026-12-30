// Cow<Path> and Cow<OsStr>, and what they become.
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
fn tool(own: bool) -> Cow<'static, Path> { if own { Cow::Owned(PathBuf::from("/usr/bin/cc")) } else { Cow::Borrowed(Path::new("cc")) } }
fn main() {
    let p = PathBuf::from(tool(true));
    let q: PathBuf = tool(false).into();
    println!("{:?} {:?}", p, q);
    let o: PathBuf = tool(false).into_owned();
    let c = OsString::from(tool(true).as_os_str());
    println!("{:?} {:?} {:?}", o, c, tool(true).join("x"));
    let s: PathBuf = PathBuf::from(Cow::Borrowed(Path::new("a/b")));
    let s2 = PathBuf::from("a/c".to_string());
    let b: Box<Path> = PathBuf::from("z").into_boxed_path();
    let b2 = PathBuf::from(b);
    println!("{:?} {:?} {:?}", s, s2, b2);
    let w: Cow<Path> = Cow::from(Path::new("w"));
    let w2: Cow<Path> = PathBuf::from("w2").into();
    let w3: Cow<OsStr> = OsString::from("w3").into();
    println!("{:?} {:?} {:?} {:?}", w, w2, w3, OsString::from(w3.clone()));
    println!("{:?}", String::from(Cow::Borrowed("t")));
    println!("{:?} {:?}", PathBuf::from(&p).to_str(), Path::new(&tool(true).to_path_buf()).file_name());
}
