fn m<A, B: std::fmt::Debug>(v: Vec<A>, f: impl Fn(A) -> B) { println!("{:?}", v.into_iter().map(f).collect::<Vec<B>>()); }
fn main() { let words = vec![" ab ", "Cd"];
 m(words.clone(), Into::<String>::into);
 m(words.clone(), Box::<str>::from);
 println!("{:?}", words.iter().copied().map(Box::<str>::from).collect::<Vec<_>>());
 println!("{:?}", words.iter().copied().map(std::rc::Rc::<str>::from).collect::<Vec<_>>());
 println!("{:?}", words.iter().copied().map(std::borrow::Cow::from).collect::<Vec<_>>());
 m(words.clone(), std::borrow::Cow::from);
}
