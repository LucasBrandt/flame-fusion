trait Service<R> { type Response; type Error; fn call(&mut self, r: R) -> Result<Self::Response, Self::Error>; }
type BoxError = Box<dyn std::error::Error + Send + Sync>;
#[derive(Clone)] struct F<T>(T); impl<T: FnMut(R) -> Result<U, E>, R, U, E> Service<R> for F<T> { type Response = U; type Error = E; fn call(&mut self, r: R) -> Result<U, E> { (self.0)(r) } }
#[derive(Clone)] struct L<S>(S); impl<S, R> Service<R> for L<S> where S: Service<R>, S::Error: Into<BoxError> { type Response = S::Response; type Error = BoxError; fn call(&mut self, r: R) -> Result<S::Response, BoxError> { self.0.call(r).map_err(Into::into) } }
trait Ext<R>: Service<R> { fn oneshot(mut self, r: R) -> Result<Self::Response, Self::Error> where Self: Sized { self.call(r) } } impl<T: ?Sized, R> Ext<R> for T where T: Service<R> {}
fn main() { let s = L(F(|x: i32| if x > 0 { Ok(x) } else { Err(BoxError::from("neg")) })); println!("{:?}", s.clone().oneshot(3)); println!("{}", s.oneshot(-3).unwrap_err()); let t = L(F(|x: i32| if x > 0 { Ok(x) } else { Err("neg") })); println!("{:?}", t.oneshot(-3).unwrap_err().to_string()); }
