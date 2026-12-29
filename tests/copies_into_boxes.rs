// Rc<str>, Box<str> and the like made from a borrowed string or slice have a copy of their own.
use std::rc::Rc; use std::sync::Arc;
fn main() {
    let mut s = String::from("abc");
    let a: Rc<str> = Rc::from(s.as_str()); let b: Rc<str> = Rc::from(&s[..]); let c: Box<str> = Box::from(&*s);
    let d: Arc<str> = s.as_str().into(); let e: Box<str> = s.as_str().into(); let f = Arc::<str>::from(s.as_ref() as &str);
    let g: Box<str> = From::from(&s[..]); let h: Option<Box<str>> = Some(&*s).map(Into::into); let i: Vec<Rc<str>> = [&*s].into_iter().map(Rc::from).collect();
    let j: Box<dyn std::error::Error> = s.as_str().into(); let k: Box<dyn std::error::Error> = Box::from(s.as_str());
    let l = s.as_str().to_owned().into_boxed_str(); let r: Rc<String> = Rc::from(s.clone());
    s.push('x');
    println!("{s} {a} {b} {c} {d} {e} {f} {g} {h:?} {i:?} {j} {k} {l} {r}");
    let mut v = vec![1, 2]; let w: Vec<Box<[i32]>> = [&v[..]].into_iter().map(Box::from).collect(); let x: Vec<Rc<[i32]>> = [&v[..]].into_iter().map(Rc::from).collect(); let y: Option<Box<[i32]>> = Some(&v[..]).map(Into::into); let z: Box<[i32]> = Box::from(&v[..]);
    v[0] = 9; println!("{v:?} {w:?} {x:?} {y:?} {z:?}");
    let ch: Vec<char> = vec![97u8, 98].into_iter().map(Into::into).collect(); let st: Vec<String> = vec!["a", "b"].into_iter().map(Into::into).collect(); println!("{ch:?} {st:?}");
    let mut m: Box<str> = "lit".into(); m.make_ascii_uppercase(); println!("{m}");
    let mut n: Rc<str> = Rc::from("lit"); Rc::get_mut(&mut n).unwrap().make_ascii_uppercase(); println!("{n} {}", "lit");
    let mut o: Rc<str> = Rc::from("lit"); let p = o.clone(); Rc::make_mut(&mut o).make_ascii_uppercase(); println!("{o} {p}");
}
