// Every way from one of these to another, by into and by from.
use std::ffi::{OsStr, OsString}; use std::path::{Path, PathBuf}; use std::borrow::Cow;
fn main() {
    let a: OsString = String::from("x").into(); let b = OsString::from(String::from("y")); let c = OsString::from("z"); let d: OsString = Path::new("p").into();
    let e: PathBuf = String::from("x").into(); let f = PathBuf::from(OsString::from("y")); let g: PathBuf = OsStr::new("z").into(); let h: PathBuf = Cow::Borrowed(Path::new("c")).into();
    let i: OsString = Cow::Borrowed(OsStr::new("c")).into(); let j: OsString = PathBuf::from("q").into();
    println!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", a, b, c, d, e, f, g, h, i, j);
    passed_on();
}
fn passed_on() {
    let a: Option<PathBuf> = Some(OsStr::new("a")).map(From::from); let b: Option<PathBuf> = Some("b").map(Into::into); let c = Some(OsStr::new("c")).map(PathBuf::from);
    let d: Option<PathBuf> = Some(OsStr::new("d")).map(Into::into); let e: Option<OsString> = Some(Path::new("e")).map(From::from); let f: Vec<PathBuf> = vec![String::from("f")].into_iter().map(From::from).collect();
    let g: Option<PathBuf> = Some(Cow::Borrowed(Path::new("g"))).map(From::from); let h: Option<OsString> = Some(PathBuf::from("h")).map(Into::into);
    println!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", a, b, c, d, e, f, g, h);
}
