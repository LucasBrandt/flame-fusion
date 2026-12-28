// Tricks that libraries like syn, quote and proc-macro2 are built on.
#![allow(unused, clippy::all)]

mod nested_const_args {
    use std::ops::BitOr;
    pub struct H<const B: bool>;
    impl BitOr<H<false>> for H<false> {
        type Output = H<false>;
        fn bitor(self, _r: H<false>) -> H<false> { H::<false> }
    }
    static I: std::sync::Once = std::sync::Once::new();
    fn init() { println!("init"); }
    pub fn main() { let _ = H::<false> | H::<false>; I.call_once(init); I.call_once(init); }
}

mod type_and_function {
    mod a { #[derive(Debug, Default)] pub struct Ident { pub n: u8 } }
    mod b { use super::a::Ident; #[allow(non_snake_case)] pub fn Ident(x: u8) -> Ident { Ident::default().plus(x) } impl Ident { pub fn plus(self, x: u8) -> Ident { super::a::Ident { n: self.n + x } } } }
    mod t { #[derive(Debug)] pub struct Tok { pub span: u8 } #[allow(non_snake_case)] pub fn Tok(span: u8) -> Tok { Tok { span: span * 2 } } }
    fn takes(f: fn(u8) -> t::Tok) -> t::Tok { f(4) }
    pub fn main() { println!("{:?} {:?} {:?}", b::Ident(3), t::Tok(1), takes(t::Tok)); use t::Tok; let Tok { span } = Tok(5); println!("{}", span); }
}

mod nearer_method {
    use std::fmt;
    #[derive(Debug, Clone, Copy)] pub struct Span { inner: u8 }
    pub struct Ident { s: Span }
    impl Ident { pub fn span(&self) -> Span { self.s } }
    trait Frag { fn span(&self) -> Option<Span> { None } fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result; }
    impl Frag for Ident { fn span(&self) -> Option<Span> { Some(self.span()) } fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("id") } }
    impl<T: Frag + ?Sized> Frag for &T { fn span(&self) -> Option<Span> { <T as Frag>::span(*self) } fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { Frag::fmt(*self, f) } }
    enum T { I(Ident), O }
    impl fmt::Debug for T { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { match self { T::I(t) => { let mut d = f.debug_struct("I"); d.field("s", &t.span().inner); d.finish() } T::O => Ok(()) } } }
    struct Ad<X>(X);
    impl<X: Frag> Ad<X> { fn span(&self) -> Option<Span> { self.0.span() } }
    impl<X: Frag> fmt::Display for Ad<X> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { Frag::fmt(&self.0, f) } }
    pub fn main() { let i = Ident { s: Span { inner: 3 } }; println!("{:?} {}", Ad(&i).span(), Ad(&i)); println!("{:?} {:?}", T::I(i), T::O); }
}

mod overloads_by_item {
    use std::iter;
    #[derive(Clone, Debug)] pub struct Tree(u8);
    #[derive(Clone, Debug)] pub struct Stream { v: Vec<Tree> }
    impl Extend<Tree> for Stream { fn extend<I: IntoIterator<Item = Tree>>(&mut self, i: I) { i.into_iter().for_each(|t| self.v.push(t)); } }
    impl Extend<Stream> for Stream { fn extend<I: IntoIterator<Item = Stream>>(&mut self, i: I) { self.v.extend(i.into_iter().flatten()); } }
    impl IntoIterator for Stream { type Item = Tree; type IntoIter = std::vec::IntoIter<Tree>; fn into_iter(self) -> std::vec::IntoIter<Tree> { self.v.into_iter() } }
    trait ToT { fn to(&self, s: &mut Stream); }
    impl ToT for Stream { fn to(&self, s: &mut Stream) { s.extend(iter::once(self.clone())); } }
    impl ToT for u8 { fn to(&self, s: &mut Stream) { s.extend(Stream { v: vec![Tree(*self)] }); s.extend(Some(Tree(9))); } }
    pub fn main() { let mut a = Stream { v: vec![Tree(1)] }; let b = a.clone(); b.to(&mut a); 5u8.to(&mut a); println!("{:?}", a); }
}

mod marker_functions {
    pub enum Marker {}
    pub trait Token { fn peek(c: &str) -> bool; fn display() -> &'static str; }
    pub trait IntoSpans<S> { fn into_spans(self) -> S; }
    impl IntoSpans<u8> for u8 { fn into_spans(self) -> u8 { self } }
    impl<S> IntoSpans<S> for Marker { fn into_spans(self) -> S { match self {} } }
    #[derive(Debug)] pub struct Comma { pub span: u8 }
    #[allow(non_snake_case)] pub fn Comma<S: IntoSpans<u8>>(s: S) -> Comma { Comma { span: s.into_spans() } }
    impl Token for Comma { fn peek(c: &str) -> bool { c.starts_with(',') } fn display() -> &'static str { "`,`" } }
    #[derive(Debug)] pub struct Ident { pub s: String }
    #[allow(non_snake_case)] pub fn Ident(m: Marker) -> Ident { match m {} }
    impl Token for Ident { fn peek(c: &str) -> bool { c.starts_with('a') } fn display() -> &'static str { "identifier" } }
    pub trait Peek: private::Sealed { type Token: Token; }
    impl<F: Copy + FnOnce(Marker) -> T, T: Token> Peek for F { type Token = T; }
    mod private { pub trait Sealed {} impl<F: Copy + FnOnce(super::Marker) -> T, T: super::Token> Sealed for F {} }
    struct Buf(&'static str);
    impl Buf { fn peek<T: Peek>(&self, token: T) -> bool { let _ = token; T::Token::peek(self.0) } 
      fn look<T: Peek>(&self, token: T) -> &'static str { if peek_impl(self, T::Token::peek) { let _ = token; T::Token::display() } else { "no" } } }
    fn peek_impl(b: &Buf, peek: fn(&str) -> bool) -> bool { peek(b.0) }
    pub fn main() {
        let (a, b) = (Buf(",x"), Buf("abc"));
        println!("{} {} {} {}", a.peek(Comma), a.peek(Ident), b.peek(Comma), b.peek(Ident));
        println!("{} {}", a.look(Comma), a.look(Ident));
        println!("{:?}", Comma(3u8));
    }
}

mod boxed_iterators {
    use std::ops::{Deref, DerefMut};
    struct NoDrop<T: ?Sized>(std::mem::ManuallyDrop<T>);
    impl<T> NoDrop<T> { fn new(v: T) -> Self { NoDrop(std::mem::ManuallyDrop::new(v)) } }
    impl<T: ?Sized> Deref for NoDrop<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
    impl<T: ?Sized> DerefMut for NoDrop<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
    trait IterMutTrait<'a, T: 'a>: DoubleEndedIterator<Item = &'a mut T> + ExactSizeIterator<Item = &'a mut T> {}
    trait IterTrait<'a, T: 'a>: Iterator<Item = &'a T> + DoubleEndedIterator + ExactSizeIterator { fn clone_box(&self) -> Box<NoDrop<dyn IterTrait<'a, T> + 'a>>; }
    struct Priv<'a, T: 'a> { last: std::slice::IterMut<'a, T> }
    impl<'a, T: 'a> Iterator for Priv<'a, T> { type Item = &'a mut T; fn next(&mut self) -> Option<&'a mut T> { self.last.next() } }
    impl<'a, T: 'a> DoubleEndedIterator for Priv<'a, T> { fn next_back(&mut self) -> Option<&'a mut T> { self.last.next_back() } }
    impl<'a, T: 'a> ExactSizeIterator for Priv<'a, T> { fn len(&self) -> usize { self.last.len() } }
    impl<'a, T: 'a, I> IterMutTrait<'a, T> for I where I: DoubleEndedIterator<Item = &'a mut T> + ExactSizeIterator<Item = &'a mut T> + 'a {}
    impl<'a, T: 'a, I> IterTrait<'a, T> for I where I: DoubleEndedIterator<Item = &'a T> + ExactSizeIterator<Item = &'a T> + Clone + 'a { fn clone_box(&self) -> Box<NoDrop<dyn IterTrait<'a, T> + 'a>> { Box::new(NoDrop::new(self.clone())) } }
    struct IterMut<'a, T: 'a> { inner: Box<NoDrop<dyn IterMutTrait<'a, T, Item = &'a mut T> + 'a>> }
    struct Iter<'a, T: 'a> { inner: Box<NoDrop<dyn IterTrait<'a, T> + 'a>> }
    impl<'a, T> Iterator for IterMut<'a, T> { type Item = &'a mut T; fn next(&mut self) -> Option<&'a mut T> { self.inner.next() } }
    impl<'a, T> DoubleEndedIterator for IterMut<'a, T> { fn next_back(&mut self) -> Option<&'a mut T> { self.inner.next_back() } }
    impl<'a, T> ExactSizeIterator for IterMut<'a, T> { fn len(&self) -> usize { self.inner.len() } }
    impl<'a, T> Iterator for Iter<'a, T> { type Item = &'a T; fn next(&mut self) -> Option<&'a T> { self.inner.next() } }
    impl<'a, T> DoubleEndedIterator for Iter<'a, T> { fn next_back(&mut self) -> Option<&'a T> { self.inner.next_back() } }
    impl<'a, T> Clone for Iter<'a, T> { fn clone(&self) -> Self { Iter { inner: self.inner.clone_box() } } }
    #[derive(Debug)] struct P { x: u8 }
    pub fn main() {
        let mut v = vec![P { x: 1 }, P { x: 2 }, P { x: 3 }];
        { let mut it: IterMut<P> = IterMut { inner: Box::new(NoDrop::new(Priv { last: v.iter_mut() })) }; println!("{}", it.len()); it.next().unwrap().x = 9; it.next_back().unwrap().x = 7; it.next().unwrap().x += 1; assert!(it.next().is_none()); }
        let mut a: Iter<P> = Iter { inner: Box::new(NoDrop::new(v.iter())) }; a.next(); let b = a.clone(); println!("{:?} {:?}", a.collect::<Vec<_>>(), b.rev().map(|p| p.x).collect::<Vec<_>>());
    }
}

mod iterator_objects {
    trait Both<'a, T: 'a>: DoubleEndedIterator<Item = &'a T> + ExactSizeIterator<Item = &'a T> { fn hi(&self) -> u8 { 5 } }
    impl<'a, T: 'a, I> Both<'a, T> for I where I: DoubleEndedIterator<Item = &'a T> + ExactSizeIterator<Item = &'a T> {}
    pub fn main() {
        let v = vec![1, 2, 3, 4];
        let mut b: Box<dyn Both<'_, i32> + '_> = Box::new(v.iter());
        println!("{:?} {:?} {}", b.next_back(), b.next(), b.len());
        println!("{}", b.hi());
        let r = b.map(|x| x + 1).rev().collect::<Vec<_>>();
        println!("{:?}", r);
    }
}

mod blanket_over_iterators {
    trait Both<T>: Iterator<Item = T> { fn hi(&self) -> u8 { 5 } fn two(&mut self) -> Option<T> { self.next(); self.next() } }
    impl<T, I> Both<T> for I where I: Iterator<Item = T> {}
    trait Plain { fn yo(&self) -> u8 { 6 } }
    impl<I: Iterator> Plain for I {}
    pub fn main() {
        let v = vec![1, 2, 3, 4];
        println!("{}", v.iter().yo());
        println!("{}", v.iter().hi());
        println!("{:?}", v.iter().two());
        let b: Box<dyn Plain + '_> = Box::new(v.iter());
        println!("{}", b.yo());
        let mut c: Box<dyn Both<&i32> + '_> = Box::new(v.iter());
        println!("{} {:?}", c.hi(), c.two());
    }
}

mod copy_and_clone {
    #[derive(Debug)] struct C { a: u8 } impl Copy for C {} impl Clone for C { fn clone(&self) -> C { println!("clone"); *self } }
    #[derive(Debug)] struct G<T> { a: T } impl<T: Copy> Copy for G<T> {} impl<T: Copy> Clone for G<T> { fn clone(&self) -> G<T> { println!("cloneg"); *self } }
    #[derive(Clone, Debug)] struct H { c: C, v: Vec<C> }
    fn same<T: Clone>(t: &T) -> T { t.clone() }
    pub fn main() { let c = C { a: 1 }; let mut d = c; d.a = 2; let e = c.clone(); println!("{:?} {:?} {:?} {:?}", c, d, e, same(&d)); let g = G { a: 1 }; let h = g; println!("{:?} {:?}", h.clone(), g); let v = vec![c, d]; println!("{:?}", v.clone()); let h = H { c, v }; println!("{:?}", h.clone()); println!("{:?}", Some(c).clone()); }
}

mod assigned_in_macro {
    struct B { t: u8, c: String }
    fn pb(s: &str) -> Result<B, String> { if s.is_empty() { Err("e".into()) } else { Ok(B { t: 1, c: s.to_string() }) } }
    macro_rules! br { ($c:ident in $e:expr) => { match pb(&$e) { Ok(b) => { $c = b.c; _ = $c; b.t } Err(e) => { return Err(e); } } } }
    #[derive(Debug)] struct A { t: u8, m: usize }
    fn f(s: &str) -> Result<A, String> { let content; Ok(A { t: br!(content in s), m: content.len() }) }
    pub fn main() { println!("{:?} {:?}", f("abc"), f("")); }
}

mod autoref_by_value {
    #[derive(Debug, Clone)] struct A(u8);
    struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
    trait F<'a> { type Ret: Iterator<Item = &'a A>; fn outer(self) -> Self::Ret; }
    impl<'a> F<'a> for &'a [A] { type Ret = std::iter::Filter<std::slice::Iter<'a, A>, fn(&&A) -> bool>; fn outer(self) -> Self::Ret { fn is(a: &&A) -> bool { a.0 > 1 } self.iter().filter(is) } }
    trait N { fn n(self) -> usize; } impl N for &Vec<D> { fn n(self) -> usize { self.len() } }
    struct S { attrs: Vec<A>, ds: Vec<D>, c: u8 }
    fn go(s: &mut S) -> usize { println!("{:?}", s.attrs.outer().collect::<Vec<_>>()); println!("{}", s.attrs.len()); s.ds.n() + s.ds.n() }
    pub fn main() { let mut s = S { attrs: vec![A(1), A(2), A(3)], ds: vec![D("x")], c: 1 }; println!("{}", go(&mut s)); println!("{}", s.c); }
}

fn main() {
    nested_const_args::main();
    type_and_function::main();
    nearer_method::main();
    overloads_by_item::main();
    marker_functions::main();
    boxed_iterators::main();
    iterator_objects::main();
    blanket_over_iterators::main();
    copy_and_clone::main();
    assigned_in_macro::main();
    autoref_by_value::main();
}
