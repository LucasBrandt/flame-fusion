use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::path::{self, Component, Path, PathBuf};
use std::rc::Rc;
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Entry { path: PathBuf, name: Option<OsString>, size: u64 }
fn show<P: AsRef<Path>>(p: P) -> String { p.as_ref().display().to_string() }
fn show2(p: impl AsRef<Path> + Clone) -> usize { let q = p.clone(); q.as_ref().components().count() + p.as_ref().iter().count() }
fn all(ps: &[&dyn AsRef<Path>]) -> usize { ps.len() }
fn norm(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => { out.pop(); }
            Component::CurDir => {}
            Component::Normal(x) => out.push(x),
            Component::RootDir => out.push("/"),
            Component::Prefix(_) => unreachable!(),
        }
    }
    out
}
fn grow(p: &mut PathBuf, n: usize) { for i in 0..n { p.push(format!("d{i}")); } }
fn main() {
    let samples = ["", "/", "a", "a/", "/a//b/../c/./d.tar.gz", "./x/.hidden", "..", "a/..", "//double", "foo/bar.", "héé/ü.txt", ".", "./", "a/./b", "/.."];
    for s in samples {
        let p = Path::new(s);
        println!("{:?} | {:?} | {:?} {:?} {:?} {:?} {:?} | {:?} | {} {}", p, p.components().collect::<Vec<_>>(), p.parent(), p.file_name(), p.file_stem(), p.extension(), p.file_prefix(), norm(p), p.is_absolute(), p.has_root());
        println!("   {:?} {:?} {:?} {:?}", p.with_extension("rs"), p.with_file_name("zz"), p.join("q/r"), p.join("/abs"));
        println!("   {:?}", p.ancestors().map(|a| a.display().to_string()).collect::<Vec<_>>());
        println!("   {:?} {:?}", p.components().rev().map(|c| c.as_os_str().to_owned()).collect::<Vec<OsString>>(), p.iter().next_back());
        println!("   {:?} {:?}", p.with_added_extension("bak"), p.components().next_back().map(|_| 1));
    }
    println!("{} {} {} {}", show("a/b"), show(String::from("x")), show(PathBuf::from("y/z")), show(&Path::new("w")));
    println!("{} {}", show2("a/b"), show2(PathBuf::from("/a/b")));
    println!("{}", all(&[&"a", &String::from("b"), &PathBuf::from("c")]));
    let mut p = PathBuf::from("/root"); grow(&mut p, 3); println!("{}", p.display());
    let mut e = Entry { path: p.clone(), name: p.file_name().map(|x| x.to_os_string()), size: 3 };
    grow(&mut e.path, 1);
    println!("{:?} {:#?}", e, Entry::default());
    println!("{:?} {}", p, p < e.path);
    let mut set = HashSet::new(); set.insert(PathBuf::from("a//b")); println!("{}", set.contains(Path::new("a/b/")));
    let mut m: BTreeMap<PathBuf, Vec<u8>> = BTreeMap::new();
    m.entry("z/1".into()).or_default().push(1); m.entry(PathBuf::from("a/2")).or_default().push(2); m.entry("a.b/2".into()).or_default().push(3);
    println!("{:?}", m);
    let hm: HashMap<OsString, i32> = [("k".into(), 1)].into_iter().collect(); println!("{:?} {:?}", hm.get(OsStr::new("k")), hm);
    println!("{:?} {:?}", Path::new("/a/b").strip_prefix("/a"), Path::new("/a/b").strip_prefix("b"));
    println!("{} {} {}", Path::new("/a/bc").starts_with("/a/b"), Path::new("/a/b/c").ends_with("b/c"), Path::new("/a/b") == Path::new("/a//b/."));
    let o = OsString::from("Foo"); println!("{:?} {:?} {:?} {}", o, o.to_str(), o.clone().into_string(), o.to_string_lossy());
    let c: Cow<str> = p.to_string_lossy(); println!("{}", c);
    let r: Rc<Path> = Rc::from(Path::new("rc")); println!("{:?} {}", r, r.display());
    let b: Box<Path> = Path::new("bx").into(); println!("{:?}", b);
    println!("{:>8}|{:<8}|{:^8}|", Path::new("ab").display(), Path::new("ab").display(), Path::new("ab").display());
    println!("{:?} {}", path::MAIN_SEPARATOR, path::is_separator('/'));
    let col: PathBuf = ["a", "b", "c"].iter().collect(); println!("{:?}", col);
    let mut it = Path::new("/a/b/c").components(); it.next(); it.next(); println!("{:?} {:?}", it.as_path(), it);
    let s: &Path = "conv".as_ref(); println!("{:?}", s);
    let s: &OsStr = "conv".as_ref(); println!("{:?}", s);
    println!("{}", p.to_str().unwrap().len());
    if let Some(ext @ ("rs" | "toml")) = Path::new("a.rs").extension().and_then(OsStr::to_str) { println!("src {ext}"); }
    match Path::new("a.rs").extension().and_then(|s| s.to_str()) { Some("rs") => println!("rs"), _ => println!("no") }
    println!("{:?}", std::panic::catch_unwind(|| PathBuf::from("a").set_extension("x/y")).is_err());
    println!("{:?}", { let mut x = PathBuf::from("a/b.txt/"); x.set_extension("md"); x });
    let v = vec![PathBuf::from("b"), PathBuf::from("a")]; let mut w = v.clone(); w.sort(); println!("{:?} {:?} {:?}", v, w, w.iter().map(|p| p.as_path()).max());
}
