// Which of several `impl Into<..>` is meant can show only in the pattern that the result is taken apart with.
#[derive(Debug, Clone)]
struct Tracked(String);
#[derive(Debug, Clone)]
enum Commit<T> { Commit(T), Peek(T) }
impl<T> Commit<T> { fn into_inner(self) -> T { match self { Commit::Commit(x) | Commit::Peek(x) => x } } }
#[derive(Debug, Clone)]
enum Parsed<T, E> { CommitOk(T), PeekOk(T), CommitErr(E), PeekErr(E) }
impl<T> Into<Result<Commit<T>, Commit<Tracked>>> for Parsed<T, String> {
    fn into(self) -> Result<Commit<T>, Commit<Tracked>> {
        match self {
            Parsed::CommitOk(t) => Ok(Commit::Commit(t)),
            Parsed::PeekOk(t) => Ok(Commit::Peek(t)),
            Parsed::CommitErr(e) => Err(Commit::Commit(Tracked(e))),
            Parsed::PeekErr(e) => Err(Commit::Peek(Tracked(e))),
        }
    }
}
impl<T> Into<Result<(T, Commit<()>), Commit<Tracked>>> for Parsed<T, String> {
    fn into(self) -> Result<(T, Commit<()>), Commit<Tracked>> {
        match self {
            Parsed::CommitOk(t) => Ok((t, Commit::Commit(()))),
            Parsed::PeekOk(t) => Ok((t, Commit::Peek(()))),
            Parsed::CommitErr(e) => Err(Commit::Commit(Tracked(e))),
            Parsed::PeekErr(e) => Err(Commit::Peek(Tracked(e))),
        }
    }
}
fn value<T>(p: Parsed<T, String>) -> Result<T, String> {
    match p.into() {
        Ok((v, _)) => Ok(v),
        Err(error) => Err(error.into_inner().0),
    }
}
fn other<T>(p: Parsed<T, String>) -> Result<T, String> {
    match p.into() {
        Ok(Commit::Commit(v)) | Ok(Commit::Peek(v)) => Ok(v),
        Err(error) => Err(error.into_inner().0),
    }
}
fn early<T>(p: Parsed<T, String>) -> Option<T> {
    match p.into() {
        Err(e) => { println!("{}", e.into_inner().0.len()); None }
        Ok((v, _)) => Some(v),
    }
}
fn by_let<T>(p: Parsed<T, String>) -> Option<Commit<()>> {
    let r = p.into();
    if let Ok((_, c)) = r { return Some(c); }
    None
}
// Two that differ only in what is inside, for a type with parameters.
struct Pair<A, B>(A, B);
impl<A, B> Into<Vec<A>> for Pair<A, B> { fn into(self) -> Vec<A> { vec![self.0] } }
impl<A, B> Into<Option<B>> for Pair<A, B> { fn into(self) -> Option<B> { Some(self.1) } }
impl<A: Clone, B> TryInto<[A; 2]> for Pair<A, B> { type Error = String; fn try_into(self) -> Result<[A; 2], String> { Ok([self.0.clone(), self.0]) } }
impl<A, B: std::fmt::Debug> TryInto<(B,)> for Pair<A, B> { type Error = String; fn try_into(self) -> Result<(B,), String> { Err(format!("no {:?}", self.1)) } }
fn len(v: Vec<u8>) -> usize { v.len() }
fn first<T>(p: Pair<T, u8>) -> T {
    let mut v: Option<u8> = p.into();
    match v { Some(n) => println!("some {}", n + 1), None => {} }
    v = None;
    println!("{:?}", v);
    todo()
}
fn todo<T>() -> T { panic!("nothing") }

// The same with what comes out only known as `Self::Output`, and with the way back.
mod parser {
#[derive(Debug, Clone)]
pub struct Tracked<E>(E);
use super::Commit;
#[derive(Debug, Clone)]
pub enum Step<T, E> { CommitOk(T), PeekOk(T), CommitErr(E), PeekErr(E) }
use Step::*;
use super::Commit as C;
pub type Two<O, E> = Result<(O, Commit<()>), Commit<Tracked<E>>>;
impl<T, E> Into<Result<Commit<T>, Commit<Tracked<E>>>> for Step<T, E> {
    fn into(self) -> Result<Commit<T>, Commit<Tracked<E>>> {
        match self { CommitOk(t) => Ok(C::Commit(t)), PeekOk(t) => Ok(C::Peek(t)), CommitErr(e) => Err(C::Commit(Tracked(e))), PeekErr(e) => Err(C::Peek(Tracked(e))) }
    }
}
impl<O, E> Into<Two<O, E>> for Step<O, E> {
    fn into(self) -> Two<O, E> {
        match self { CommitOk(t) => Ok((t, C::Commit(()))), PeekOk(t) => Ok((t, C::Peek(()))), CommitErr(e) => Err(C::Commit(Tracked(e))), PeekErr(e) => Err(C::Peek(Tracked(e))) }
    }
}
impl<O, E> From<Two<O, E>> for Step<O, E> { fn from(r: Two<O, E>) -> Self { match r { Ok((x, _)) => PeekOk(x), Err(e) => PeekErr(e.into_inner().0) } } }
pub trait Once { type Error; }
impl Once for &str { type Error = String; }
pub trait Parser<Input: Once> {
    type Output;
    fn stream(&mut self, input: &mut Input) -> Step<Self::Output, <Input as Once>::Error>;
    fn parse(&mut self, mut input: Input) -> Result<(Self::Output, Input), <Input as Once>::Error> {
        match self.stream(&mut input).into() {
            Ok((v, _)) => Ok((v, input)),
            Err(error) => Err(error.into_inner().0),
        }
    }
    fn result(&mut self, mut input: Input) -> Two<Self::Output, <Input as Once>::Error> { self.stream(&mut input).into() }
}
pub struct Num;
impl<'a> Parser<&'a str> for Num { type Output = i32; fn stream(&mut self, input: &mut &'a str) -> Step<i32, String> { match input.parse() { Ok(n) => CommitOk(n), Err(_) => PeekErr(input.to_string()) } } }
pub fn main() { println!("{:?} {:?}", Num.parse("12"), Num.parse("x")); println!("{:?} {:?}", Num.result("12"), Num.result("x")); println!("{:?}", Step::from(Num.result("x"))); }
}

fn main() {
    parser::main();
    println!("{}", len(Pair(1, "x").into()));
    let o: Option<&str> = Pair(1u8, "x").into();
    println!("{:?}", o);
    let Ok::<[u8; 2], String>([a, b]) = Pair(1u8, "x").try_into() else { return };
    println!("{}", a + b);
    let r: Result<(&str,), String> = Pair(1u8, "x").try_into();
    println!("{:?}", r);
    println!("{}", std::panic::catch_unwind(|| first::<i32>(Pair(1, 2))).is_err());
    println!("{:?} {:?}", value(Parsed::CommitOk(1)), value::<i32>(Parsed::PeekErr("no".into())));
    println!("{:?} {:?}", other(Parsed::PeekOk(1)), other::<i32>(Parsed::CommitErr("no".into())));
    println!("{:?} {:?}", early(Parsed::PeekOk(1)), early::<i32>(Parsed::CommitErr("no".into())));
    println!("{:?} {:?}", by_let(Parsed::PeekOk(1)), by_let::<i32>(Parsed::CommitErr("no".into())).is_none());
}
