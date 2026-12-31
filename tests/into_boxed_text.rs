// `into()` a boxed text or list, right away or once it shows.
fn show(b: Box<str>) { println!("{}", b); }
fn main() { let s = String::from("x"); let k = s.into(); let q: Box<str> = k; show(q);
 let v: Vec<u8> = vec![1]; let k = v.into(); let q: Box<[u8]> = k; println!("{:?}", q);
 let k = "a".into(); show(k); let k = String::from("b").into(); show(k); let k: Box<str> = String::from("c").into(); show(k); 
 let k = Box::<str>::from("d").into(); let q: String = k; println!("{}", q); let k = std::borrow::Cow::Borrowed("e").into(); show(k);
 let k = 'c'.into(); let q: String = k; println!("{}", q); let k = String::from("b").try_into(); let r: Result<Box<str>, _> = k; println!("{:?}", r); }
