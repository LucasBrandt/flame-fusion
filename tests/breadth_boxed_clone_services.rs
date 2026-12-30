trait Service<R> { type Response; type Error; fn call(&mut self, r: R) -> Result<Self::Response, Self::Error>; }
impl<R, S: Service<R> + ?Sized> Service<R> for Box<S> { type Response = S::Response; type Error = S::Error; fn call(&mut self, r: R) -> Result<S::Response, S::Error> { (**self).call(r) } }
trait CloneS<R>: Service<R> { fn clone_box(&self) -> Box<dyn CloneS<R, Response = Self::Response, Error = Self::Error> + Send + Sync>; }
impl<R, T> CloneS<R> for T where T: Service<R> + Send + Sync + Clone + 'static { fn clone_box(&self) -> Box<dyn CloneS<R, Response = T::Response, Error = T::Error> + Send + Sync> { Box::new(self.clone()) } }
struct BC<T, U, E>(Box<dyn CloneS<T, Response = U, Error = E> + Send + Sync>); impl<T, U, E> BC<T, U, E> { fn new<S>(s: S) -> Self where S: Service<T, Response = U, Error = E> + Clone + Send + Sync + 'static { BC(Box::new(s)) } }
impl<T, U, E> Clone for BC<T, U, E> { fn clone(&self) -> Self { BC(self.0.clone_box()) } } impl<T, U, E> Service<T> for BC<T, U, E> { type Response = U; type Error = E; fn call(&mut self, r: T) -> Result<U, E> { self.0.call(r) } }
#[derive(Clone)] struct F<T>(T); impl<T: FnMut(R) -> Result<U, E>, R, U, E> Service<R> for F<T> { type Response = U; type Error = E; fn call(&mut self, r: R) -> Result<U, E> { (self.0)(r) } }
#[derive(Clone)] struct M<S, N>(S, N); impl<R, S: Service<R>, N: FnMut(S::Response) -> U, U> Service<R> for M<S, N> { type Response = U; type Error = S::Error; fn call(&mut self, r: R) -> Result<U, S::Error> { self.0.call(r).map(|x| (self.1)(x)) } }
fn main() { let mut b = BC::new(M(F(|x: i32| if x > 0 { Ok::<i32, String>(x) } else { Err("neg".to_string()) }), |x: i32| format!("<{x}>"))); let mut c = b.clone(); println!("{:?} {:?}", b.call(1), c.clone().call(-1)); println!("{:?}", c.call(5)); }
