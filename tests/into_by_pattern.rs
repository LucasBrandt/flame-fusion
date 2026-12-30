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

fn main() {
    println!("{}", len(Pair(1, "x").into()));
    let o: Option<&str> = Pair(1u8, "x").into();
    println!("{:?}", o);
    let Ok([a, b]) = Pair(1u8, "x").try_into() else { return };
    println!("{}", a + b);
    let r: Result<(&str,), String> = Pair(1u8, "x").try_into();
    println!("{:?}", r);
    println!("{}", std::panic::catch_unwind(|| first::<i32>(Pair(1, 2))).is_err());
    println!("{:?} {:?}", value(Parsed::CommitOk(1)), value::<i32>(Parsed::PeekErr("no".into())));
    println!("{:?} {:?}", other(Parsed::PeekOk(1)), other::<i32>(Parsed::CommitErr("no".into())));
    println!("{:?} {:?}", early(Parsed::PeekOk(1)), early::<i32>(Parsed::CommitErr("no".into())));
    println!("{:?} {:?}", by_let(Parsed::PeekOk(1)), by_let::<i32>(Parsed::CommitErr("no".into())).is_none());
}
