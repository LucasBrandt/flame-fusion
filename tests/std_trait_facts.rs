use std::ffi::OsString; use std::str::FromStr; use std::net::IpAddr; use std::path::PathBuf;
struct Infer<T>(std::marker::PhantomData<T>);
trait ViaEnum { fn p(&self) -> &'static str; } trait Named {} impl<E: Named> ViaEnum for &&&&&Infer<E> { fn p(&self) -> &'static str { "enum" } }
trait ViaOs { fn p(&self) -> &'static str; } impl<T: From<OsString> + Clone> ViaOs for &&&&Infer<T> { fn p(&self) -> &'static str { let _: T = T::from(OsString::from("x")); "from os string" } }
trait ViaOsStr { fn p(&self) -> &'static str; } impl<T: for<'s> From<&'s std::ffi::OsStr> + Clone> ViaOsStr for &&&Infer<T> { fn p(&self) -> &'static str { "from os str" } }
trait ViaString { fn p(&self) -> &'static str; } impl<T: From<String> + Clone> ViaString for &&Infer<T> { fn p(&self) -> &'static str { "from string" } }
trait ViaStr { fn p(&self) -> &'static str; } impl<T: for<'s> From<&'s str> + Clone> ViaStr for &Infer<T> { fn p(&self) -> &'static str { "from str" } }
trait ViaParse { fn p(&self) -> &'static str; } impl<T: FromStr<Err = E>, E: Into<Box<dyn std::error::Error + Send + Sync>>> ViaParse for Infer<T> { fn p(&self) -> &'static str { "parse" } }
macro_rules! how { ($($t:ty),*) => { $( println!("{:<20} {}", stringify!($t), { let i = Infer::<$t>(std::marker::PhantomData); (&&&&&&i).p() }); )* } }
#[derive(Clone)] struct A; impl Named for A {} #[derive(Clone)] struct B; impl From<OsString> for B { fn from(_: OsString) -> B { B } } #[derive(Clone)] struct C; impl From<&str> for C { fn from(_: &str) -> C { C } }
#[derive(Clone)] struct D; impl FromStr for D { type Err = std::fmt::Error; fn from_str(_: &str) -> Result<D, std::fmt::Error> { Ok(D) } } #[derive(Clone)] struct S(String); impl From<String> for S { fn from(s: String) -> S { S(s) } }
trait HasDefault { fn q(&self) -> bool { true } } impl<T: Default> HasDefault for &Infer<T> {} trait NoDefault { fn q(&self) -> bool { false } } impl<T> NoDefault for Infer<T> {}
trait IsDisplay { fn r(&self) -> &'static str { "display" } } impl<T: std::fmt::Display> IsDisplay for &&Infer<T> {} trait IsDebug { fn r(&self) -> &'static str { "debug" } } impl<T: std::fmt::Debug> IsDebug for &Infer<T> {} trait IsNone { fn r(&self) -> &'static str { "none" } } impl<T> IsNone for Infer<T> {}
macro_rules! has { ($($t:ty),*) => { $( println!("{:<20} {} {}", stringify!($t), { let i = Infer::<$t>(std::marker::PhantomData); (&&i).q() }, { let i = Infer::<$t>(std::marker::PhantomData); (&&&i).r() }); )* } }
fn main() { how!(A, B, C, D, S, String, PathBuf, OsString, i32, u8, f64, bool, char, IpAddr, std::net::SocketAddr, std::num::NonZeroU8);
  has!(A, i32, String, &str, Option<A>, Option<i32>, Vec<A>, Vec<u8>, (), (i32, u8), (A, i32), [u8; 3], [A; 2], &A, &i32, PathBuf, std::cell::Cell<i32>, Box<str>, Box<A>, std::rc::Rc<i32>, std::time::Duration, std::time::Instant, char, std::collections::HashMap<A, i32>, std::cmp::Ordering, std::num::NonZeroU8, Result<i32, i32>, fn(i32) -> i32, IpAddr, std::fmt::Error); }
