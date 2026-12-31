// `let f = Iterator::next;`: whose method that is, and what it gives, only shows where f is called.
fn sz<T>(t: T) -> usize { std::mem::size_of_val(&t) }
fn nm<T>(_: &T) -> &'static str { std::any::type_name::<T>() }
fn b(x: &[u8]) -> usize { x[0] as usize }

fn main() {
    later();
    more();
    chained();
    lent();
}

fn later() {
    let f = ToString::to_string; println!("{}", f(&5));
    let f = Clone::clone; println!("{}", sz(f(&5u8)));
    let f = AsRef::as_ref; let x: &[u8] = f(&"abc"); println!("{:?}", x);
    let f = Iterator::next; let mut i = 0u8..3; println!("{:?} {}", f(&mut i), std::mem::size_of_val(&i));
    let f = Iterator::count; println!("{:?}", f(0..3));
    let f = PartialEq::eq; println!("{:?}", f(&1, &1));
    let f = Ord::cmp; println!("{:?}", f(&1, &2));
    let f = Ord::max; println!("{:?}", sz(f(1u16, 2)));
    let f = std::ops::Add::add; println!("{:?}", sz(f(1u16, 2u16)));
    let f = std::ops::Neg::neg; println!("{:?}", f(1i16));
    let f = Default::default; let x: u8 = f(); println!("{:?}", x);
    let f = std::borrow::ToOwned::to_owned; println!("{:?}", sz(f("abc")));
    let f = std::fmt::Debug::fmt; struct S; impl std::fmt::Debug for S { fn fmt(&self, w: &mut std::fmt::Formatter) -> std::fmt::Result { let g = std::fmt::Debug::fmt; g(&3, w) } } println!("{:?}", S); let _ = |w: &mut std::fmt::Formatter| f(&3u8, w);
    let f = <_ as Clone>::clone; println!("{}", sz(f(&5u16)));
    let f = Iterator::rev; println!("{:?}", sz(f(vec![1u8, 2].into_iter()).next()));
    let f = Iterator::enumerate; println!("{:?}", f(vec![1u8, 2].into_iter()).next());
    let f = Iterator::collect::<Vec<_>>; println!("{:?}", f(vec![1u8, 2].into_iter()));
    let f = Iterator::sum::<u8>; println!("{:?}", f(vec![1u8, 2].into_iter()));
    let f = TryInto::try_into; let r: Result<u8, _> = f(300i32); println!("{:?}", r.is_err());
    let f = str::parse::<u8>; println!("{:?}", f("3"));
    let f = Vec::len; println!("{:?}", f(&vec![1u8]));
    let f = Option::unwrap; println!("{:?}", sz(f(Some(1u8))));
    let f = Some; println!("{:?}", sz(f(1u32)));
    let f = Vec::into_iter; println!("{:?}", sz(f(vec![1u32]).next().unwrap()));
}

fn more() {
    let f = AsRef::as_ref; let x: &[u8] = f(&"abc"); println!("{:?}", x);
    let f = std::borrow::ToOwned::to_owned; println!("{:?}", sz(f("abc")));
    println!("{:?}", ["abc"].iter().map(|x| *x).map(ToOwned::to_owned).map(|x: String| sz(x)).max());
    println!("{:?}", [&[1u8][..]].iter().map(|x| *x).map(ToOwned::to_owned).map(sz).max());
    let f = Iterator::rev; println!("{:?}", sz(f(vec![1u8, 2].into_iter()).next()));
    let f = Iterator::next; println!("{:?}", sz(f(&mut vec![1u8, 2].into_iter())));
    println!("{}", sz(Iterator::next(&mut vec![1u8, 2].into_iter())));
    println!("{}", sz(vec![1u8, 2].into_iter().next()));
    let f = Iterator::next; println!("{:?}", nm(&f(&mut vec![1u8, 2].into_iter())));
    println!("{:?}", <&str as Into<String>>::into("a"));
}

fn chained() {
    println!("{:?}", [&[1u8][..]].iter().map(|x| *x).map(ToOwned::to_owned).map(|x| sz(x)).max());
    println!("{:?}", [&[1u8][..]].iter().map(|x| *x).map(|x| x.to_owned()).map(sz).max());
    println!("{:?}", [&[1u8][..]].iter().map(|x| *x).map(|x| ToOwned::to_owned(x)).map(sz).max());
    println!("{:?}", [&[1u8][..]].iter().map(|x| *x).map(<[u8]>::to_owned).map(sz).max());
    println!("{:?}", [&[1u8][..]].iter().map(|x| *x).map(<[u8]>::to_vec).map(sz).max());
    println!("{:?}", ["abc"].iter().map(AsRef::as_ref).map(|x: &[u8]| x.len() as u8 + x[0]).max());
    let g = |a: &'static str| a.as_ref(); let x: &[u8] = g("abc"); println!("{:?}", x);
    let f = |i: &mut std::vec::IntoIter<u8>| Iterator::next(i); println!("{}", sz(f(&mut vec![1u8, 2].into_iter())));
    let f = Iterator::count; println!("{}", sz(f(vec![1u8, 2].into_iter())));
    let f = Iterator::last; println!("{}", sz(f(vec![1u8, 2].into_iter())));
    let f = Iterator::last; println!("{}", sz(f(1u8..3)));
    let f: fn(std::ops::Range<u8>) -> Option<u8> = Iterator::last; println!("{}", sz(f(1u8..3)));
    println!("{:?}", [1u8..3].into_iter().map(Iterator::last).map(sz).max());
    println!("{:?}", [vec![1u8]].into_iter().map(IntoIterator::into_iter).map(Iterator::last).map(sz).max());
}

fn lent() {
    let r = &"abc"; let x: &[u8] = r.as_ref(); println!("{:?}", x);
    fn h<'a>(a: &'a &'static str) -> &'a [u8] { a.as_ref() } println!("{:?}", h(&"abc"));
    println!("{:?}", ["abc"].iter().map(|a| b(a.as_ref())).max());
    println!("{:?}", ["abc"].iter().map(|a| -> &[u8] { AsRef::as_ref(a) }).max());
    println!("{:?}", ["abc".to_string()].iter().map(AsRef::<[u8]>::as_ref).map(b).max());
    println!("{:?}", ["abc".to_string()].iter().map(AsRef::as_ref).map(b).max());
    println!("{:?}", ["abc"].iter().map(AsRef::<[u8]>::as_ref).map(b).max());
    let s: &[u8] = &[1]; println!("{} {}", std::mem::size_of_val(&s.to_owned()), std::mem::size_of_val(&s.to_vec()));
    let o = s.to_owned(); println!("{} {}", std::mem::size_of_val(&o), std::any::type_name_of_val(&o));
    let o: std::borrow::Cow<[u8]> = s.into(); println!("{}", std::mem::size_of_val(&o.into_owned()));
}
