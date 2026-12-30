// Boxes, Rcs and Arcs of paths and of an OsStr, made with into and from.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::rc::Rc;
use std::ffi::{OsStr, OsString};
struct C { p: Arc<Path>, o: Rc<OsStr>, s: Arc<str>, b: Box<Path>, l: Arc<[u8]> }
fn make(p: &Path, o: OsString) -> C { C { p: p.into(), o: o.into(), s: String::from("s").into(), b: p.into(), l: vec![1u8, 2].into() } }
fn main() {
    let c = make(Path::new("a/b"), OsString::from("os"));
    println!("{:?} {:?} {:?} {:?} {:?}", c.p, c.o, c.s, c.b, c.l);
    let a: Arc<Path> = PathBuf::from("x/y").into();
    let r = Rc::<Path>::from(PathBuf::from("r"));
    let r2 = Rc::<Path>::from(Path::new("r2"));
    let a2 = Arc::clone(&a);
    println!("{:?} {:?} {:?} {:?} {}", a, r, r2, a2.file_name(), Arc::ptr_eq(&a, &a2));
    let b: Box<OsStr> = OsString::from("bo").into();
    let b2: Box<OsStr> = OsStr::new("bo2").into();
    let o: Arc<OsStr> = OsStr::new("ao").into();
    println!("{:?} {:?} {:?} {}", b, b2, o, a.join("z").display());
    let bb: Rc<Path> = c.b.into();
    println!("{:?} {}", bb, bb.as_ref() == Path::new("a/b"));
}
