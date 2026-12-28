// Shapes of code from the crates behind strum, async-trait, derive_more and clap.
#![allow(unused, clippy::all)]

mod paths_on_borrows {
    trait Acc { type E; fn next(&mut self) -> Result<Option<u8>, Self::E>; fn pair(&mut self) -> Result<(Option<u8>, Option<u8>), Self::E> { Ok((self.next()?, self.next()?)) } }
    impl<A: ?Sized + Acc> Acc for &mut A { type E = A::E; fn next(&mut self) -> Result<Option<u8>, A::E> { (**self).next() } }
    struct L { v: Vec<u8>, b: *const u8 } impl Acc for L { type E = String; fn next(&mut self) -> Result<Option<u8>, String> { Ok(self.v.pop()) } }
    fn sum<X: Acc>(mut m: X) -> Result<u32, X::E> { let mut t = 0; while let Some(x) = Acc::next(&mut m)? { t += x as u32; if x == 9 { let p = Acc::pair(&mut m)?; println!("{:?}", p); } } let r = &mut m; assert!(Acc::next(r)?.is_none()); Ok(t) }
    pub fn main() { let mut l = L { v: vec![1, 2, 3, 9, 4], b: std::ptr::null() }; println!("{:?} {}", sum(&mut l), l.v.len()); l.v = vec![5]; println!("{:?} {}", sum(L { v: vec![7], b: l.b }), l.v.len()); unsafe { println!("{}", std::mem::size_of_val(&*std::ptr::addr_of!(l.b))); } }
}

mod partitions {
    use std::collections::HashSet; struct I(u8); impl I { fn name(&self) -> String { format!("i{}", self.0) } }
    pub fn main() { let v = vec![("a", I(1)), ("b", I(2)), ("c", I(3))];
      let (x, y): (Vec<_>, Vec<_>) = v.iter().filter_map(|(n, i)| if *n == "z" { None } else { Some((n, i)) }).partition(|(_, i)| i.0 > 1);
      let names: Vec<String> = y.iter().map(|(n, i)| { let s = i.name(); format!("{}{}", n, s) }).collect(); println!("{:?} {}", names, x.len());
      let (s, t): (HashSet<_>, HashSet<_>) = (1u8..9).partition(|n| n % 3 == 0); let mut s: Vec<_> = s.into_iter().collect(); s.sort(); println!("{:?} {}", s, t.len());
      let (p, q) = v.into_iter().partition::<Vec<_>, _>(|(_, i)| i.0 == 2); println!("{} {}", p[0].1.name(), q[1].1.name()); }
}

mod downcasts {
    use std::any::Any; use std::rc::Rc; use std::sync::Arc; use std::fmt::Debug;
    #[derive(Clone, Debug, PartialEq)] struct P(u8, String);
    #[derive(Clone)] struct V { inner: Arc<dyn Any + Send + Sync + 'static>, id: u8 }
    impl V { fn new<T: Any + Clone + Send + Sync + 'static>(t: T) -> Self { let inner = Arc::new(t); Self { inner, id: 1 } }
     fn get<T: Any + Clone + Send + Sync + 'static>(&self) -> Option<&T> { self.inner.downcast_ref::<T>() }
     fn into<T: Any + Clone + Send + Sync>(self) -> Result<T, Self> { let id = self.id; let v = Arc::downcast::<T>(self.inner).map_err(|inner| Self { inner, id })?; Ok(Arc::try_unwrap(v).unwrap_or_else(|a| (*a).clone())) } }
    fn show<T: Any + Debug + Clone + Send + Sync>(v: V) { match v.into::<T>() { Ok(t) => println!("ok {:?}", t), Err(v) => println!("no {} {}", v.id, v.get::<P>().is_some()) } }
    pub fn main() { let v = V::new(P(1, "x".into())); let w = v.clone(); println!("{:?} {:?}", v.get::<P>(), v.get::<u8>()); show::<u8>(v.clone()); show::<P>(v); show::<P>(w); show::<String>(V::new(String::from("s"))); show::<Option<u8>>(V::new(Some(3u8)));
     let r: Rc<dyn Any> = Rc::new(5i32); let k = r.clone(); let n: Result<Rc<i32>, _> = Rc::downcast(r); println!("{} {}", n.is_ok(), Rc::strong_count(&k)); println!("{}", k.downcast::<String>().is_err());
     let b: Box<dyn Any> = Box::new(P(2, String::new())); println!("{:?}", <dyn Any>::downcast_ref::<P>(&*b)); println!("{:?}", b.downcast::<P>().unwrap()); }
}

mod defaults_and_hashes {
    #[derive(Debug, Clone, PartialEq)] struct St(u8); impl St { const fn plain() -> Self { St(7) } }
    impl Default for &'_ St { fn default() -> Self { const S: St = St::plain(); &S } } impl Default for St { fn default() -> Self { St(1) } }
    #[derive(Debug, Default)] struct H<'a> { s: &'a St, o: St }
    fn pick(o: Option<&St>) -> &St { o.unwrap_or_default() } fn gen<T: Default>() -> T { T::default() }
    pub fn main() { hashes(); println!("{:?} {:?} {:?}", pick(None), pick(Some(&St(2))), St::default()); println!("{:?}", H::default()); let r: &St = Default::default(); println!("{:?} {:?} {:?}", r, gen::<&St>(), gen::<St>()); let t: (&St, St) = Default::default(); println!("{:?}", t); }
    fn hashes() { use std::hash::{Hash, Hasher}; #[derive(Default)] struct W(Vec<u8>); impl Hasher for W { fn finish(&self) -> u64 { 0 } fn write(&mut self, b: &[u8]) { self.0.push(b.len() as u8); self.0.extend_from_slice(b); } }
     let mut w = W::default(); std::ffi::OsStr::new("hé").hash(&mut w); std::ffi::OsString::from("ab").hash(&mut w); println!("{:?}", w.0); }
}

mod self_in_types {
    #[derive(Debug, Clone, Default)] struct Cmd { name: String, usage: Option<String>, subs: Vec<Self> }
    impl Cmd { fn subs_mut(&mut self) -> impl Iterator<Item = &mut Self> { self.subs.iter_mut() }
     fn build(&mut self) { for sc in &mut self.subs { if sc.usage.is_none() { use std::fmt::Write; let mut s = String::new(); s.push_str(sc.name.as_str()); write!(s, "!").unwrap(); sc.usage = Some(s); } sc.build(); }
      for sc in self.subs_mut() { sc.name.push('+'); if sc.usage.is_none() { println!("none"); } } } }
    #[derive(Debug, Clone)] struct Tree<T> { v: T, kids: Vec<Self>, up: Option<Box<Self>> } #[derive(Debug, Clone)] enum E<T> { A(T), B(Box<Self>, Vec<Self>) }
    impl<T: Clone> Tree<T> { fn first(&self) -> T { match self.kids.first() { Some(k) => k.first(), None => self.v.clone() } } } impl<T: Copy> E<T> { fn get(&self) -> T { match self { E::A(t) => *t, E::B(b, v) => if v.is_empty() { b.get() } else { v[0].get() } } } }
    pub fn main() { let mut c = Cmd { name: "a".into(), usage: None, subs: vec![Cmd { name: "b".into(), ..Default::default() }] }; c.build(); println!("{:?}", c);
     let t = Tree { v: 1, kids: vec![Tree { v: 2, kids: vec![], up: None }], up: Some(Box::new(Tree { v: 3, kids: vec![], up: None })) }; println!("{} {}", t.first(), t.up.as_ref().unwrap().v); println!("{:?}", E::B(Box::new(E::A(4u8)), vec![]).get()); }
}

mod through_deref {
    use std::ops::{Deref, DerefMut}; #[derive(Clone, Debug)] struct S { t: String } impl Deref for S { type Target = str; fn deref(&self) -> &str { &self.t } }
    #[derive(Clone, Debug)] struct W<T>(Vec<T>); impl<T> Deref for W<T> { type Target = Vec<T>; fn deref(&self) -> &Vec<T> { &self.0 } } impl<T> DerefMut for W<T> { fn deref_mut(&mut self) -> &mut Vec<T> { &mut self.0 } }
    struct C { long: Option<S>, short: Option<S> } impl C { fn ver(&self, l: bool) -> &str { if l { self.long.as_deref().or(self.short.as_deref()).unwrap_or_default() } else { self.short.as_deref().unwrap_or("none") } } }
    pub fn main() { println!("<{}{}>", d(&None), d(&Some("q".into()))); let c = C { long: None, short: Some(S { t: "1.2".into() }) }; println!("{} {}", c.ver(true), c.ver(false)); println!("[{}]", C { long: None, short: None }.ver(true));
     let mut w = Some(W(vec![3, 1])); println!("{:?}", w.as_deref()); if let Some(v) = w.as_deref_mut() { v.push(5); v.sort(); } println!("{:?} {}", w, w.as_deref().map_or(0, |v| v.len()));
     let r: Result<S, u8> = Ok(S { t: "ok".into() }); println!("{:?}", r.as_deref()); }
    #[allow(dead_code)] fn d(o: &Option<String>) -> &str { o.as_deref().unwrap_or_default() }
}

mod several_from_iter {
    struct TS(Vec<String>); impl FromIterator<TS> for TS { fn from_iter<I: IntoIterator<Item = TS>>(i: I) -> Self { let mut v = vec![]; for t in i { v.extend(t.0); } TS(v) } } impl FromIterator<char> for TS { fn from_iter<I: IntoIterator<Item = char>>(i: I) -> Self { TS(i.into_iter().map(|c| c.to_string()).collect()) } }
    type R<T> = Result<T, String>; fn one(n: u8) -> R<TS> { if n > 5 { Err(format!("big {}", n)) } else { Ok(TS(vec![n.to_string()])) } }
    fn all(v: &[Vec<u8>]) -> R<TS> { v.iter().map(|w| { w.iter().map(|n| { let t = one(*n)?; Ok(TS(vec![t.0[0].clone(), ";".into()])) }).collect::<R<TS>>() }).collect() }
    pub fn main() { more(); println!("{:?}", all(&[vec![1, 2], vec![3]]).map(|t| t.0)); println!("{:?}", all(&[vec![1, 9], vec![3]]).map(|t| t.0)); let o: Option<TS> = [Some('a'), Some('b')].into_iter().collect(); println!("{:?}", o.map(|t| t.0)); }
    #[derive(Debug)] struct Pn<T, P> { v: Vec<(T, P)>, last: Option<T> } enum Pr<T, P> { Both(T, P), End(T) }
    impl<T, P: Default> FromIterator<T> for Pn<T, P> { fn from_iter<I: IntoIterator<Item = T>>(i: I) -> Self { let mut v = vec![]; let mut last = None; for t in i { if let Some(l) = last.replace(t) { v.push((l, P::default())); } } Pn { v, last } } }
    impl<T, P> FromIterator<Pr<T, P>> for Pn<T, P> { fn from_iter<I: IntoIterator<Item = Pr<T, P>>>(i: I) -> Self { let mut r = Pn { v: vec![], last: None }; for x in i { match x { Pr::Both(a, b) => r.v.push((a, b)), Pr::End(a) => r.last = Some(a) } } r } }
    trait Tell { fn tell(&self) -> String; } impl Tell for TS { fn tell(&self) -> String { self.0.join("") } } impl<T: Tell, P> Tell for Pn<T, P> { fn tell(&self) -> String { let mut s: String = self.v.iter().map(|x| x.0.tell() + ",").collect(); if let Some(l) = &self.last { s += &l.tell(); } s } }
    #[allow(dead_code)] fn more() { let n: Pn<_, u8> = (1..4u8).enumerate().map(|(i, n)| { let t = one(n + i as u8).unwrap(); t }).collect(); println!("{}", n.tell());
     let p: Pn<u8, char> = vec![Pr::Both(1, 'a'), Pr::End(2)].into_iter().collect(); println!("{:?}", p); let r: Result<Pn<_, u8>, String> = [1u8, 2].iter().map(|n| one(*n)).collect(); println!("{}", r.unwrap().tell());
     let o: Option<Result<TS, u8>> = vec![Some(Ok('q')), Some(Err(3))].into_iter().collect(); println!("{:?}", o.map(|r| r.map(|t| t.0))); }
}

mod items_by_bounds {
    use std::iter; #[derive(Clone)] enum Ei<L, R> { Left(L), Right(R) }
    impl<L, R, T> Iterator for Ei<L, R> where L: Iterator<Item = T>, R: Iterator<Item = T> { type Item = T; fn next(&mut self) -> Option<Self::Item> { match self { Ei::Left(l) => l.next(), Ei::Right(r) => r.next() } } }
    struct It<'a, T: 'a> { inner: Box<dyn Iterator<Item = &'a T> + 'a> } impl<'a, T> Iterator for It<'a, T> { type Item = &'a T; fn next(&mut self) -> Option<&'a T> { self.inner.next() } }
    #[derive(Debug)] struct Ty(u8); trait Ext { fn len(&self) -> usize; fn val<'t>(&self, v: &'t Vec<Ty>, o: &'t Ty) -> Result<Ei<It<'t, Ty>, iter::Once<&'t Ty>>, String> { if self.len() > 1 { Ok(Ei::Left(It { inner: Box::new(v.iter()) })) } else if self.len() == 1 { Ok(Ei::Right(iter::once(o))) } else { Err("none".into()) } } }
    impl<T> Ext for [T] { fn len(&self) -> usize { self.len() } } impl<T> Ext for Vec<T> { fn len(&self) -> usize { self.as_slice().len() } }
    trait Tk { fn tk(&self) -> String; } impl<'a, T: ?Sized + Tk> Tk for &'a T { fn tk(&self) -> String { (**self).tk() } } impl Tk for Ty { fn tk(&self) -> String { format!("t{}", self.0) } }
    fn f(a: &Vec<&u8>) -> Result<String, String> { let v = vec![Ty(1), Ty(2)]; let o = Ty(9); let t: Vec<_> = a.val(&v, &o)?.collect(); Ok(t.iter().map(|x| x.tk()).collect::<Vec<_>>().join("-")) }
    fn g(c: bool, v: &Vec<Ty>, x: &Ty) -> String { if c { Ei::Left(iter::once(x)) } else { Ei::Right(iter::empty()) }.chain(v).map(|t| t.tk()).collect() }
    pub fn main() { more(); println!("{:?} {:?} {:?}", f(&vec![&1, &2]), f(&vec![&1]), f(&vec![])); println!("{} {}", g(true, &vec![Ty(3)], &Ty(4)), g(false, &vec![Ty(3)], &Ty(4))); }
    fn h(n: usize) -> String { ["a"].iter().map(|s| s.to_string()).chain(match n { 0 => Ei::Left(iter::empty()), 1 => Ei::Right(iter::once("b".to_string())), _ => Ei::Right(iter::once(format!("({})", n))) }).collect::<Vec<_>>().join(", ") }
    fn k(b: bool, v: &[u8]) -> impl Iterator<Item = u8> + '_ { if b { Ei::Left(v.iter().copied()) } else { Ei::Right(iter::once(7)) } }
    fn more() { println!("{} {} {}", h(0), h(1), h(2)); println!("{:?} {:?}", k(true, &[1, 2]).collect::<Vec<_>>(), k(false, &[]).max()); let e = [1u8]; println!("{:?}", e.iter().chain(if e.len() > 3 { &e[..] } else { &[] }).count()); for x in [1, 2].iter().chain(if e.is_empty() { None } else { Some(&5) }) { print!("{} ", x); } println!(); }
}

mod variants_and_aliases {
    mod p { #[derive(Clone, Copy, Debug)] pub enum Arg<'a> { Int(usize), Ident(&'a str), Pair { a: u8 }, Unit } type Ident<'a> = &'a str; type Unit = u8; type Pair = (u8, u8);
     pub fn id(s: &str) -> Option<Ident<'_>> { let p: Pair = (1, 2); let u: Unit = p.0; if s.len() > u as usize { Some(s) } else { None } } pub fn mk(s: &str) -> Arg<'_> { id(s).map(Arg::Ident).unwrap_or(Arg::Unit) } pub fn d(a: Arg<'_>) -> usize { match a { Arg::Int(n) => n, Arg::Ident(i) => i.len(), Arg::Pair { a } => a as usize, Arg::Unit => 77 } } }
    enum Par { Pos(usize), Named(String) } impl<'a> From<p::Arg<'a>> for Par { fn from(a: p::Arg<'a>) -> Self { match a { p::Arg::Int(i) => Self::Pos(i), p::Arg::Ident(i) => Self::Named(i.to_owned()), _ => Self::Pos(0) } } }
    pub fn main() { for a in [p::mk("abc"), p::mk("a"), p::Arg::Int(4), p::Arg::Pair { a: 6 }] { println!("{:?} {}", a, p::d(a)); match a.into() { Par::Pos(n) => println!("{}", n), Par::Named(s) => println!("{}", s) } } }
}

mod references_to_references {
    #[derive(Debug)] enum A { X(u8), Y(String) } enum Pair<T, P> { Both(T, P), End(T) }
    impl<T, P> Pair<T, P> { fn value_mut(&mut self) -> &mut T { match self { Pair::Both(t, _) => t, Pair::End(t) => t } } }
    trait V { fn a(&mut self, n: &mut A) { walk(self, n); } fn n(&mut self, n: &mut u8) { *n += 1; } }
    fn walk<T: V + ?Sized>(v: &mut T, n: &mut A) { match n { A::X(x) => v.n(x), A::Y(s) => s.push('!') } }
    struct Me; impl V for Me {} fn plain(n: &mut A) { if let A::X(5) = n { *n = A::Y("five".into()); } }
    fn all<T: V + ?Sized>(v: &mut T, list: &mut Vec<A>) { let last = list.len() - 1; for mut el in list.iter_mut().enumerate().map(|(i, a)| if i == last { Pair::End(a) } else { Pair::Both(a, ',') }) { let it = el.value_mut(); v.a(it); plain(it); plain(el.value_mut()); } }
    pub fn main() { more(); let mut l = vec![A::X(1), A::Y("y".into()), A::X(4)]; all(&mut Me, &mut l); println!("{:?}", l); let mut a = A::X(5); let mut r = &mut a; let rr = &mut r; plain(rr); Me.a(rr); println!("{:?}", a); }
    #[derive(Debug)] struct S(u8); fn see(a: &A) -> usize { match a { A::X(n) => *n as usize, A::Y(s) => s.len() } } fn inc(n: &mut u8) { *n += 1; } fn rd(n: &u8) -> u8 { *n } fn st(s: &mut S) { s.0 += 1; } fn sr(s: &S) -> u8 { s.0 }
    fn more() { let mut a = A::X(5); { let mut r = &mut a; println!("{}", see(&r)); println!("{}", see(&&r)); plain(&mut r); println!("{}", see(&r)); } let mut n = 1u8; { let mut m = &mut n; inc(&mut m); inc(m); println!("{} {}", rd(&m), rd(&&*m)); let mut k = &mut m; inc(&mut k); inc(k); println!("{}", rd(&k)); }
     let mut s = S(1); { let mut t = &mut s; st(&mut t); st(t); println!("{}", sr(&t)); let u = &mut t; st(u); println!("{}", sr(u)); } println!("{:?} {} {:?}", a, n, s);
     let mut v = vec![1u8, 2]; for mut x in v.iter_mut() { inc(&mut x); inc(x); } println!("{:?}", v); let mut o = Some(3u8); if let Some(mut x) = o.as_mut() { inc(&mut x); } println!("{:?}", o); }
}

mod global_paths_in_patterns {
    fn f(o: Option<u8>) -> u8 { if let ::core::option::Option::Some(r) = o { r } else { match o { ::core::option::Option::None => 9, ::std::option::Option::Some(_) => 1 } } }
    pub fn main() { println!("{} {}", f(Some(3)), f(None)); if let ::core::option::Option::Some(r) = ::core::option::Option::None::<u8> { println!("{}", r); } let ::std::ops::Range { start, .. } = 3..4; println!("{}", start); }
}

fn main() {
    paths_on_borrows::main();
    partitions::main();
    downcasts::main();
    defaults_and_hashes::main();
    self_in_types::main();
    through_deref::main();
    several_from_iter::main();
    items_by_bounds::main();
    variants_and_aliases::main();
    references_to_references::main();
    global_paths_in_patterns::main();
}
