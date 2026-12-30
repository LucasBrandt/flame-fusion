mod http { pub struct Request<T> { pub body: T } impl<T> Request<T> { pub fn into_body(self) -> T { self.body } } }
mod sealed { pub trait Sealed {} impl Sealed for crate::http::Request<crate::Body> {} }
pub struct Body(i32);
pub type Request<T = Body> = http::Request<T>;
mod ext { pub mod request { use crate::{Request, Body, sealed}; pub trait RequestExt: sealed::Sealed + Sized { fn into_limited(self) -> Body; fn both<E: Default>(self) -> (E, Body) { (E::default(), self.into_limited()) } } impl RequestExt for Request { fn into_limited(self) -> Body { Body(self.into_body().0 + 1) } } } }
pub use self::ext::request::RequestExt;
mod extract { pub type Request<T = crate::Body> = crate::http::Request<T>; pub mod parts { use super::Request; use crate::{Body, RequestExt}; pub async fn from(req: Request) -> i32 { req.into_limited().0 } pub trait From2: Sized { async fn from2(req: Request) -> Self; } impl From2 for i32 { async fn from2(req: Request) -> Self { req.into_limited().0 } } impl From2 for String { async fn from2(req: Request) -> Self { i32::from2(req).await.to_string() } } pub fn b() -> Body { Body(3) } } }
fn main() { use std::task::*; let mut f = Box::pin(async { use extract::parts::From2; println!("{} {}", extract::parts::from(Request { body: Body(1) }).await, String::from2(Request { body: extract::parts::b() }).await) }); let _ = f.as_mut().poll(&mut Context::from_waker(Waker::noop())); }
use std::future::Future;
