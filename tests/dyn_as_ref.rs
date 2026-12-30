// Trait objects of AsRef, AsMut and Borrow: what comes out depends on what the object was made from, as text or as bytes.
use std::borrow::Borrow;
use std::path::Path;
struct Member<'a> { buf: Box<dyn AsRef<[u8]> + 'a>, name: Box<dyn AsRef<str>> }
struct Own(Vec<u8>);
impl AsRef<[u8]> for Own { fn as_ref(&self) -> &[u8] { &self.0[1..] } }
struct Grow(Vec<u8>);
impl AsMut<Vec<u8>> for Grow { fn as_mut(&mut self) -> &mut Vec<u8> { &mut self.0 } }
fn size(b: &dyn AsRef<[u8]>) -> usize { b.as_ref().len() }
fn push(b: &mut dyn AsMut<Vec<u8>>) { b.as_mut().push(9); }
fn main() {
    let data = vec![1u8, 2, 3];
    let all: Vec<Member> = vec![
        Member { buf: Box::new(vec![1u8, 2]), name: Box::new("a") },
        Member { buf: Box::new(data.as_slice()), name: Box::new(String::from("bc")) },
        Member { buf: Box::new(Own(vec![7, 8])), name: Box::new("d".to_string()) },
        Member { buf: Box::new("text"), name: Box::new("e") },
        Member { buf: Box::new([5u8; 4]), name: Box::new("f") },
    ];
    for m in &all {
        let b: &[u8] = (*m.buf).as_ref();
        println!("{} {} {:?} {}", m.buf.as_ref().as_ref().len(), size(&*m.buf), b, (*m.name).as_ref());
    }
    let mut g = Grow(vec![]); push(&mut g); let mut v = vec![1u8]; push(&mut v); println!("{:?} {:?}", g.0, v);
    let p: Vec<Box<dyn AsRef<Path>>> = vec![Box::new("x/y"), Box::new(String::from("z")), Box::new(Path::new("p").to_path_buf())];
    for x in &p { println!("{:?}", x.as_ref().as_ref().file_name()); }
    let b: Vec<Box<dyn Borrow<str>>> = vec![Box::new(String::from("k")), Box::new("l")];
    for x in &b { let s: &str = (**x).borrow(); println!("{}", s.len()); }
    more();
}
#[allow(dead_code)]
fn more() {
    use std::rc::Rc; use std::borrow::Cow; use std::ffi::OsStr;
    let l: Vec<Box<dyn AsRef<str>>> = vec![Box::new(Rc::<str>::from("rc")), Box::new(Cow::Borrowed("cow")), Box::new(Box::<str>::from("box")), Box::new(&&"refs")];
    for x in &l { let s: &str = (**x).as_ref(); println!("{} {}", s, s.len()); }
    let l: Vec<Box<dyn AsRef<OsStr>>> = vec![Box::new("a"), Box::new(Path::new("b")), Box::new(std::ffi::OsString::from("c"))];
    for x in &l { println!("{:?}", (**x).as_ref()); }
    let l: Vec<Box<dyn AsRef<[u8]>>> = vec![Box::new(Rc::<[u8]>::from(vec![2u8])), Box::new(Cow::Borrowed(&[3u8][..]))];
    for x in l.iter() { println!("{:?} {}", (**x).as_ref(), size(&**x)); }
    fn count(n: &[&dyn AsRef<str>]) -> usize { n.iter().map(|s| s.as_ref().len()).sum() }
    println!("{}", count(&[&"ab", &String::from("c")]));
    fn any<T: AsRef<str> + ?Sized>(t: &T) -> usize { t.as_ref().len() }
    println!("{}", any(&*Box::<dyn AsRef<str>>::from(Box::new("abc") as Box<dyn AsRef<str>>)));
}
