trait Mode { type Out<T>; fn bind<T, F: FnOnce() -> T>(f: F) -> Self::Out<T>; } struct Emit; impl Mode for Emit { type Out<T> = T; fn bind<T, F: FnOnce() -> T>(f: F) -> Self::Out<T> { f() } } struct Check; impl Mode for Check { type Out<T> = (); fn bind<T, F: FnOnce() -> T>(_: F) -> Self::Out<T> {} }
trait OM { type O: Mode; type E: Mode; } struct Pk<O, E>(std::marker::PhantomData<(O, E)>); impl<O: Mode, E: Mode> OM for Pk<O, E> { type O = O; type E = E; }
trait Fx<I, E> { fn fx(i: I, e: E) -> Self; } #[derive(Debug)] struct My(String); impl Fx<&str, std::num::ParseIntError> for My { fn fx(i: &str, e: std::num::ParseIntError) -> Self { My(format!("{i} {e}")) } }
#[derive(Debug)] enum Er<F, E = F> { Soft(E), Hard(F) }
trait P<I> { type Out; type Error; fn go<M: OM>(&mut self, i: I) -> Result<Self::Out, Er<Self::Error, <<M as OM>::E as Mode>::Out<Self::Error>>>; }
impl<I, O, E, F: FnMut(I) -> Result<O, Er<E>>> P<I> for F { type Out = O; type Error = E; fn go<M: OM>(&mut self, i: I) -> Result<O, Er<E, <<M as OM>::E as Mode>::Out<E>>> { self(i).map_err(|e| match e { Er::Soft(e) => Er::Soft(M::E::bind(|| e)), Er::Hard(e) => Er::Hard(e) }) } }
fn sf(i: &'static str) -> Result<String, Er<My>> { if i.is_empty() { Err(Er::Hard(My("empty".into()))) } else { Ok(i.to_string()) } }
struct MapRes<F, G>(F, G);
impl<I: Clone, O2, E2, F, G> P<I> for MapRes<F, G> where F: P<I>, <F as P<I>>::Error: Fx<I, E2>, G: FnMut(<F as P<I>>::Out) -> Result<O2, E2> { type Out = O2; type Error = <F as P<I>>::Error;
  fn go<M: OM>(&mut self, i: I) -> Result<O2, Er<Self::Error, <<M as OM>::E as Mode>::Out<Self::Error>>> { let o = self.0.go::<Pk<Emit, M::E>>(i.clone())?; match (self.1)(o) { Ok(x) => Ok(x), Err(e) => Err(Er::Soft(M::E::bind(|| { <F as P<I>>::Error::fx(i, e) }))) } } }
fn main() { let mut m = MapRes(sf, |s: String| s.parse::<u8>()); println!("{:?} {:?} {:?} {:?}", m.go::<Pk<Emit, Emit>>("5"), m.go::<Pk<Emit, Emit>>("x"), m.go::<Pk<Emit, Check>>("300"), m.go::<Pk<Emit, Check>>("")); }
