use std::borrow::Cow;
fn main() {
    let v = vec!["a".to_string(), "b".to_string()];
    let mut s = String::from("x");
    s.extend(v.iter().map(|x| Cow::Borrowed(x.as_str())));
    s.extend([Cow::<str>::Owned("own".into())]);
    let t: String = v.iter().map(|x| Cow::Borrowed(x.as_str())).collect();
    println!("{s} {t} {}", s.capacity() >= 6);
    s.extend([Box::<str>::from("box")]);
    println!("{s}");
}
