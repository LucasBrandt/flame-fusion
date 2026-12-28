use std::borrow::Cow;
fn b(c: &Cow<str>) -> bool { matches!(c, Cow::Borrowed(_)) }
fn main() {
    let owned = String::from("s"); let list = vec![1, 2]; let f: Cow<str> = Cow::from(&owned); let g: Cow<[i32]> = Cow::from(list.clone()); let h: Cow<[i32]> = Cow::from(&list); let i: Cow<str> = "lit".into(); let j: Cow<str> = owned.clone().into();
    println!("{} {} {} {} {} {}", b(&f), matches!(g, Cow::Owned(_)), matches!(h, Cow::Borrowed(_)), b(&i), b(&j), b(&Cow::from(owned.as_str())));
    let e: Cow<str> = Cow::Borrowed(""); let mut r = e.clone(); r += "ab"; println!("{} {}", r, b(&r)); r += ""; println!("{}", b(&r)); r += "c"; println!("{} {}", r, b(&r));
    let s = e.clone() + "xy"; println!("{} {}", s, b(&s)); let t = s.clone() + ""; println!("{} {}", t, b(&t)); let u = t + Cow::Borrowed("z"); println!("{} {}", u, b(&u));
    let v = e.clone() + Cow::Owned::<str>("own".to_string()); println!("{} {}", v, b(&v)); let mut w: Cow<str> = Cow::Owned(String::new()); w += "k"; println!("{} {}", w, b(&w));
    let mut o = Cow::Owned::<str>("a".into()); o += Cow::Borrowed("b"); println!("{} {}", o, b(&o));
}
fn _more() {}
