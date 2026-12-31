// References to the text in a list, in a program that looks at memory: they know their place, and whoever compares, adds or
// looks for that text wants what is there.
#![allow(warnings)]
use std::borrow::Cow;
use std::collections::*;
use std::ffi::*;
use std::fmt::Write;
use std::path::*;
use std::rc::Rc;
fn patterns(e: &&str, name: &str) {
    println!("{:?}", (name.find(e), name.rfind(e), name.strip_suffix(e), name.split(e).count(), name.replace(e, "-"), name.matches(e).count(), name.trim_end_matches(e)));
    println!("{:?}", (name.split_once(e), name.rsplit_once(e), name.contains(e), name.starts_with(e), name.strip_prefix(e), name.replacen(e, "+", 1), name.split_inclusive(e).last()));
    println!("{:?}", (name.rsplit(e).next(), name.splitn(2, e).last(), name.rsplitn(2, e).last(), name.match_indices(e).next(), name.rmatches(e).next(), name.split_terminator(e).count(), name.trim_start_matches(e)));
}
fn f0(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", ["a", "b"].join(e));
}
fn f1(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", vec!["a".to_string(), "b".to_string()].join(e));
}
fn f2(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut s = String::new(); s.push_str(e); println!("{}", s);
}
fn f3(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut s = String::new(); s += e; println!("{}", s);
}
fn f4(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut s = String::from("ab"); s.insert_str(1, e); println!("{}", s);
}
fn f5(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut s = String::from("ab"); s.extend([*e]); s.extend(v.iter().copied()); println!("{}", s);
}
fn f6(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut s = String::from("ab"); s.replace_range(0..1, e); println!("{}", s);
}
fn f7(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let s = String::from("ab") + e; println!("{}", s);
}
fn f8(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?}", Path::new("a.html").with_extension(e), Path::new("a/.xml").ends_with(e));
}
fn f9(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?}", Path::new("a.html").with_file_name(e), Path::new("a/.xml").starts_with(e));
}
fn f10(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut p = PathBuf::from("a"); p.push(e); println!("{:?}", p); p.set_extension(e); println!("{:?}", p); println!("{:?}", p.strip_prefix(e).is_err());
}
fn f11(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.iter().collect::<PathBuf>());
}
fn f12(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{} {} {}", e == &".xml", *e == ".xml", e.eq_ignore_ascii_case(e));
}
fn f13(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?}", e.cmp(&&".html"), "a.xml".replace("a", e));
}
fn f14(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let h: HashSet<&str> = [".xml"].into_iter().collect(); println!("{} {:?}", h.contains(e), h.get(e));
}
fn f15(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut m: HashMap<String, i32> = HashMap::new(); m.insert(e.to_string(), 1); println!("{:?} {:?}", m.get(*e), m.contains_key(*e));
}
fn f16(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut b: BTreeMap<&str, i32> = BTreeMap::new(); b.insert(e, 1); println!("{:?} {:?} {:?}", b, b.get(e), b.range(*e..).count());
}
fn f17(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let c: Cow<str> = Cow::from(*e); let r: Rc<str> = Rc::from(*e); let bx: Box<str> = (*e).into(); println!("{} {} {}", c, r, bx);
}
fn f18(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?} {:?}", v.contains(e), v.binary_search(e), v.iter().position(|x| x == e));
}
fn f19(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:>8}|{:<8}|{:?}|{}|{}", e, e, e, format_args!("{}", e), e.len() + i);
}
fn f20(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?} {:?}", e.parse::<i32>().is_err(), std::env::var(e).is_err(), std::fs::read(e).is_err());
}
fn f21(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?}", std::env::var_os(e).is_none(), std::fs::File::open(e).is_err());
}
fn f22(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?}", CString::new(*e), OsString::from(e));
}
fn f23(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.iter().copied().filter(|x| x != e).collect::<Vec<&str>>());
}
fn f24(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?} {}", v.starts_with(&[e]), v.split(|x| x == e).count(), v.iter().map(|x| *x).collect::<String>());
}
fn f25(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let o = Some(e); println!("{:?} {:?}", o.map(|x| "a.xml".ends_with(x)), o.is_some_and(|x| "a.xml".contains(x)));
}
fn f26(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    fn a<T: AsRef<str>>(t: T) -> usize { t.as_ref().len() } println!("{} {}", a(e), a(&e));
}
fn f27(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    fn a<T: AsRef<Path>>(t: T) -> bool { t.as_ref().is_absolute() } println!("{}", a(e));
}
fn f28(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    fn a<T: AsRef<OsStr>>(t: T) -> usize { t.as_ref().len() } println!("{}", a(e));
}
fn f29(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    fn a<T: AsRef<[u8]>>(t: T) -> usize { t.as_ref().len() } println!("{}", a(*e));
}
fn f30(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    fn a<T: ToString>(t: T) -> String { t.to_string() } println!("{}", a(e));
}
fn f31(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    fn a(t: impl std::fmt::Display) -> String { format!("{:.2}", t) } println!("{}", a(e));
}
fn f32(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    fn a<'a>(t: impl Into<Cow<'a, str>>) -> usize { t.into().len() } println!("{}", a(*e));
}
fn f33(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut s = String::new(); s.write_str(e); write!(s, "{}{:?}", e, e); println!("{}", s);
}
fn f34(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.iter().max_by_key(|x| x.len()).map(|x| x.to_uppercase()));
}
fn f35(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.iter().min().unwrap().chars().next()); println!("{:?}", v.iter().rev().map(|x| x.to_owned()).collect::<Vec<&str>>().join("+"));
}
fn f36(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.iter().fold(String::new(), |a, x| a + x)); println!("{:?}", v.iter().zip(v.iter()).filter(|(a, b)| a == b).count());
}
fn f37(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut q: Vec<&str> = Vec::new(); q.push(e); q.extend(v.iter()); q.extend_from_slice(&[e, e]); q.insert(0, e); q.dedup(); println!("{:?}", q);
}
fn f38(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut q: Vec<String> = Vec::new(); q.push(e.to_string()); q.push((*e).into()); println!("{:?} {}", q, q.iter().any(|x| x == e)); println!("{:?}", q.iter().filter(|x| x.as_str() == *e).count());
}
fn f39(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    match *e { ".xml" => println!("x"), o => println!("{}", o) } if let &".xml" = e { println!("y"); }
}
fn f40(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", e.split(e).collect::<Vec<_>>()); println!("{:?}", String::from("a.xml").as_str().trim_end_matches(e)); println!("{:?}", char::from(e.as_bytes()[1]));
}
fn f41(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let s = String::from("a.xmlb"); println!("{:?} {:?}", s.split_once(e), s.find(e)); println!("{:?}", s.split(e).map(|p| p.len()).collect::<Vec<_>>());
}
fn f42(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", std::iter::repeat(e).take(2).map(|x| x.len()).sum::<usize>()); println!("{:?}", v.concat()); println!("{:?}", v.join(e)); println!("{:?}", [*e; 2].concat());
}
fn f43(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{} {} {}", e == &".xml", *e == ".xml", e != &".xml");
}
fn f44(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{}", e.eq_ignore_ascii_case(".XML"));
}
fn f45(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{}", e < &".xml");
}
fn f46(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let f = &".xml"; println!("{} {}", e == f, f == e);
}
fn f47(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.iter().position(|x| x == &".xml"));
}
fn f48(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", Some(e) == Some(&".xml"));
}
fn f49(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", (e, 1) == (&".xml", 1));
}
fn f50(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", [e] == [&".xml"]);
}
fn f51(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?} {:?}", v.contains(e), v.contains(&".xml"));
}
fn f52(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.binary_search(e)); 
}
fn f53(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let h: HashSet<&str> = [".xml"].into_iter().collect(); println!("{}", h.contains(e)); println!("{:?}", h.get(e));
}
fn f54(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut q: Vec<&str> = vec![".xml", ".xml"]; q.dedup(); println!("{:?}", q); q.insert(0, e); q.dedup(); println!("{:?}", q);
}
fn f55(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let q = vec![".xml"]; println!("{} {} {}", q == [*e], q[0] == *e, q.first() == Some(e));
}
fn f56(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{:?}", v.starts_with(&[e])); println!("{:?}", v.starts_with(&[*e]));
}
fn f57(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let h: BTreeSet<&str> = [".xml"].into_iter().collect(); println!("{} {:?}", h.contains(e), h.get(e));
}
fn f58(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut h: HashSet<&str> = [".xml"].into_iter().collect(); println!("{:?} {} {}", h.take(e), h.remove(e), h.insert(e));
}
fn f59(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let mut m: HashMap<&str, i32> = [(".xml", 1)].into_iter().collect(); println!("{:?} {:?}", m.get(e), m.contains_key(e)); println!("{:?} {:?}", m.get_mut(e).map(|x| *x), m.get_key_value(e)); println!("{:?}", m.remove_entry(e)); *m.entry(e).or_insert(3) += 1; println!("{}", m[e]);
}
fn f60(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let d: VecDeque<&str> = v.iter().copied().collect(); println!("{} {}", d.contains(e), d.contains(&"q")); let l: LinkedList<&str> = v.iter().copied().collect(); println!("{}", l.contains(e));
}
fn f61(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    let w: Vec<&&str> = v.iter().collect(); println!("{} {}", w.contains(&e), w.contains(&&".html")); let h: HashSet<&&str> = v.iter().collect(); println!("{} {:?}", h.contains(&e), h.get(&e));
}
fn f62(v: &Vec<&'static str>, i: usize, e: &&'static str) {
    println!("{} {}", (".a"..".y").contains(e), [".xml"; 2].contains(e));
}
fn main() {
    let v: Vec<&'static str> = vec![".html", ".xml"];
    let first: &&str = &v[0];
    let _: &(usize, usize) = unsafe { std::mem::transmute(first) };
    for (i, e) in v.iter().enumerate() {
        patterns(e, "a.xml.html");
        f0(&v, i, e);
        f1(&v, i, e);
        f2(&v, i, e);
        f3(&v, i, e);
        f4(&v, i, e);
        f5(&v, i, e);
        f6(&v, i, e);
        f7(&v, i, e);
        f8(&v, i, e);
        f9(&v, i, e);
        f10(&v, i, e);
        f11(&v, i, e);
        f12(&v, i, e);
        f13(&v, i, e);
        f14(&v, i, e);
        f15(&v, i, e);
        f16(&v, i, e);
        f17(&v, i, e);
        f18(&v, i, e);
        f19(&v, i, e);
        f20(&v, i, e);
        f21(&v, i, e);
        f22(&v, i, e);
        f23(&v, i, e);
        f24(&v, i, e);
        f25(&v, i, e);
        f26(&v, i, e);
        f27(&v, i, e);
        f28(&v, i, e);
        f29(&v, i, e);
        f30(&v, i, e);
        f31(&v, i, e);
        f32(&v, i, e);
        f33(&v, i, e);
        f34(&v, i, e);
        f35(&v, i, e);
        f36(&v, i, e);
        f37(&v, i, e);
        f38(&v, i, e);
        f39(&v, i, e);
        f40(&v, i, e);
        f41(&v, i, e);
        f42(&v, i, e);
        f43(&v, i, e);
        f44(&v, i, e);
        f45(&v, i, e);
        f46(&v, i, e);
        f47(&v, i, e);
        f48(&v, i, e);
        f49(&v, i, e);
        f50(&v, i, e);
        f51(&v, i, e);
        f52(&v, i, e);
        f53(&v, i, e);
        f54(&v, i, e);
        f55(&v, i, e);
        f56(&v, i, e);
        f57(&v, i, e);
        f58(&v, i, e);
        f59(&v, i, e);
        f60(&v, i, e);
        f61(&v, i, e);
        f62(&v, i, e);
    }
}
