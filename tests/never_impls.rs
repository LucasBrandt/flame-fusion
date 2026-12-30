use std::fmt;
trait S { fn s() -> &'static str; fn t(&self) -> String { format!("t{}", Self::s()) } const K: u8 = 3; }
impl S for ! { fn s() -> &'static str { "!" } }
impl S for u8 { fn s() -> &'static str { "u8" } }
impl S for () { fn s() -> &'static str { "()" } }
impl<T: S, E: S> S for Result<T, E> { fn s() -> &'static str { if T::s() == E::s() { "same" } else { "R" } } }
fn ms<T: S>(o: Option<T>) -> &'static str { match o { Some(_) => T::s(), None => "none" } }
fn name<T: S>(_: &Option<T>) -> &'static str { T::s() }
fn pick<T: S, E: S>(_: &Result<T, E>) -> String { format!("{} {}", T::s(), E::s()) }
fn stop() -> ! { panic!("x") }
trait Dbg { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result; } impl Dbg for ! { fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { *self } }
fn main() {
    println!("{} {}", <!>::s(), <! as S>::K);
    println!("{}", ms(None::<!>));
    println!("{}", name(&None::<!>));
    let r: Result<u8, !> = Ok(3); println!("{}", pick(&r)); println!("{}", match r { Ok(v) => v, Err(e) => e });
    let r: Result<u8, !> = Ok(3); let Ok(v) = r; println!("{}", v + 1); println!("{:?} {:?}", r, r.clone() == r);
    let f = |x: Result<u8, !>| -> u8 { match x { Ok(a) => a, Err(e) => { e.t(); 0 } } }; println!("{}", f(Ok(8)));
    let x = std::panic::catch_unwind(|| { let a = stop(); a }); println!("{}", x.is_err());
    println!("{}", <Result<u8, !> as S>::s());
    println!("{}", <Result<!, !> as S>::s());
    let v: Vec<!> = Vec::new(); println!("{}", v.len()); println!("{}", std::mem::size_of::<Option<!>>());
    println!("{}", tn(&None::<!>));
}
fn tn<T>(_: &Option<T>) -> &'static str { std::any::type_name::<T>() }
