trait Mode { type Out<T>; fn bind<T, F: FnOnce() -> T>(f: F) -> Self::Out<T>; fn map<T, U, F: FnOnce(T) -> U>(x: Self::Out<T>, f: F) -> Self::Out<U>; fn comb<T, U, V, F: FnOnce(T, U) -> V>(x: Self::Out<T>, y: Self::Out<U>, f: F) -> Self::Out<V>; }
struct Emit; struct Check;
impl Mode for Emit { type Out<T> = T; fn bind<T, F: FnOnce() -> T>(f: F) -> T { f() } fn map<T, U, F: FnOnce(T) -> U>(x: T, f: F) -> U { f(x) } fn comb<T, U, V, F: FnOnce(T, U) -> V>(x: T, y: U, f: F) -> V { f(x, y) } }
impl Mode for Check { type Out<T> = (); fn bind<T, F: FnOnce() -> T>(_: F) {} fn map<T, U, F: FnOnce(T) -> U>(_: (), _: F) {} fn comb<T, U, V, F: FnOnce(T, U) -> V>(_: (), _: (), _: F) {} }
trait Both { type O: Mode; type E: Mode; } struct Pick<O, E>(std::marker::PhantomData<(O, E)>); impl<O: Mode, E: Mode> Both for Pick<O, E> { type O = O; type E = E; }
type Res<M, T, E> = Result<<<M as Both>::O as Mode>::Out<T>, <<M as Both>::E as Mode>::Out<E>>;
trait P { type T; type E; fn run<M: Both>(&mut self, i: &mut Vec<i32>) -> Res<M, Self::T, Self::E>; }
struct One; impl P for One { type T = i32; type E = String; fn run<M: Both>(&mut self, i: &mut Vec<i32>) -> Res<M, i32, String> { match i.pop() { Some(x) if x >= 0 => Ok(M::O::bind(|| x)), Some(x) => Err(M::E::bind(|| format!("neg {x}"))), None => Err(M::E::bind(|| "end".to_string())) } } }
struct Many<A>(A); impl<A: P> P for Many<A> { type T = Vec<A::T>; type E = A::E;
  fn run<M: Both>(&mut self, i: &mut Vec<i32>) -> Res<M, Vec<A::T>, A::E> { let mut acc = M::O::bind(Vec::new); let mut n = 0; loop { let before = i.len(); match self.0.run::<Pick<M::O, Check>>(i) { Ok(o) => { n += 1; acc = M::O::comb(acc, o, |mut v, o| { v.push(o); v }); } Err(_) => { if i.len() != before { i.push(-1); } let _ = n; return Ok(acc); } } } } }
struct Len<A>(A); impl<X, A: P<T = Vec<X>>> P for Len<A> { type T = usize; type E = A::E; fn run<M: Both>(&mut self, i: &mut Vec<i32>) -> Res<M, usize, A::E> { self.0.run::<M>(i).map(|o| M::O::map(o, |v| v.len())) } }
#[derive(Debug)] enum Er<F, E = F> { Soft(E), Hard(F) }
type Re<M, T, E> = Result<(u8, <<M as Both>::O as Mode>::Out<T>), Er<E, <<M as Both>::E as Mode>::Out<E>>>;
trait Q { type T; type E: Join; fn run2<M: Both>(&mut self, i: i32) -> Re<M, Self::T, Self::E>; } trait Join: Sized { fn join(self, o: Self) -> Self; } impl Join for String { fn join(self, o: String) -> String { self + "|" + &o } }
impl<T, E: Join, F: FnMut(i32) -> Result<(u8, T), Er<E>>> Q for F { type T = T; type E = E; fn run2<M: Both>(&mut self, i: i32) -> Re<M, T, Self::E> { let (a, t) = self(i).map_err(|e| match e { Er::Soft(e) => Er::Soft(M::E::bind(|| e)), Er::Hard(e) => Er::Hard(e) })?; Ok((a, M::O::bind(|| t))) } }
struct Alt<L>(L); macro_rules! last { ($s:expr, $i:expr, $e:expr, $n:tt $($m:tt)+) => { match $s.0.$n.run2::<M>($i) { Ok(r) => Ok(r), Err(Er::Hard(e)) => Err(Er::Hard(e)), Err(Er::Soft(e)) => last!($s, $i, <M::E as Mode>::comb($e, e, |a, b| a.join(b)), $($m)+) } }; ($s:expr, $i:expr, $e:expr, end) => { Err(Er::Soft($e)) } }
impl<T, E: Join, A: Q<T = T, E = E>, B: Q<T = T, E = E>, C: Q<T = T, E = E>> Q for Alt<(A, B, C)> { type T = T; type E = E; fn run2<M: Both>(&mut self, i: i32) -> Re<M, T, E> { match self.0.0.run2::<M>(i) { Ok(r) => Ok(r), Err(Er::Hard(e)) => Err(Er::Hard(e)), Err(Er::Soft(e)) => last!(self, i, e, 1 2 end) } } }
fn is(n: i32) -> impl FnMut(i32) -> Result<(u8, i32), Er<String>> { move |i| if i == n { Ok((1, i * 2)) } else if i < 0 { Err(Er::Hard("hard".into())) } else { Err(Er::Soft(format!("not {n}"))) } }
fn main() {
    let mut a = Alt((is(1), is(2), is(3))); println!("{:?} {:?} {:?}", a.run2::<Pick<Emit, Emit>>(3), a.run2::<Pick<Emit, Emit>>(4), a.run2::<Pick<Check, Check>>(5)); println!("{:?}", a.run2::<Pick<Emit, Check>>(-1));
    println!("{:?}", Many(One).run::<Pick<Emit, Emit>>(&mut vec![1, -5, 2, 3])); println!("{:?}", Many(One).run::<Pick<Check, Emit>>(&mut vec![1, 2, 3]));
    println!("{:?} {:?}", Len(Many(One)).run::<Pick<Emit, Emit>>(&mut vec![4, 2, 3]), One.run::<Pick<Check, Emit>>(&mut vec![-3])); println!("{:?}", One.run::<Pick<Emit, Check>>(&mut vec![]));
}
