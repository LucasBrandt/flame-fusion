// `f()?` where only the ? says what kind of error f makes: the same as this function's, inside an Err<_>.
use std::fmt::Debug;

trait Failure: Sized {
    fn new(what: &str) -> Self;
}
impl Failure for () {
    fn new(_: &str) {}
}
impl Failure for String {
    fn new(what: &str) -> String {
        format!("because of {what}")
    }
}

#[derive(Debug)]
enum Err<E> {
    More,
    Error(E),
}

#[derive(Debug)]
enum Outer<E> {
    Inner(Err<E>),
    Other,
}

impl<E> From<Err<E>> for Outer<E> {
    fn from(e: Err<E>) -> Outer<E> {
        Outer::Inner(e)
    }
}

fn take<E: Failure>(n: u32) -> impl Fn(u32) -> Result<u32, Err<E>> {
    move |x| if x == 0 { Result::Err(Err::More) } else if x > n { Result::Err(Err::Error(E::new("size"))) } else { Ok(x) }
}

fn small<E: Failure>(x: u32) -> Result<bool, Err<E>> {
    let got = take(3)(x)?;
    Ok(got < 2)
}

fn outer<E: Failure + Debug>(x: u32) -> Result<bool, Outer<E>> {
    let got: bool = small::<E>(x)?;
    if got { Ok(got) } else { Result::Err(Outer::Other) }
}

fn main() {
    println!("{:?} {:?} {:?}", small::<String>(1), small::<String>(9), small::<()>(9));
    let r: Result<bool, Err<String>> = small(0);
    println!("{:?}", r);
    println!("{:?} {:?} {:?}", outer::<String>(1), outer::<String>(2), outer::<String>(9));
}
