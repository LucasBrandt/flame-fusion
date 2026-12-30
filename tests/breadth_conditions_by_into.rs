struct Choice(u8); impl From<Choice> for bool { fn from(c: Choice) -> bool { c.0 == 1 } }
struct Layer<S, N = Fields, E = Format<Full>, W = fn() -> i32> { s: std::marker::PhantomData<S>, n: N, e: E, w: W }
struct Fields; struct Full; struct Sys; struct Format<F = Full, T = Sys> { f: F, t: T }
fn layer<S>() -> Layer<S> { Layer { s: std::marker::PhantomData, n: Fields, e: Format { f: Full, t: Sys }, w: || 5 } }
impl<S, N, F, T, W> Layer<S, N, Format<F, T>, W> { fn without_time(self) -> Layer<S, N, Format<F, ()>, W> { Layer { s: self.s, n: self.n, e: Format { f: self.e.f, t: () }, w: self.w } } }
impl<S, N, E, W: Fn() -> i32> Layer<S, N, E, W> { fn go(&self) -> i32 { (self.w)() } }
fn main() { let c = Choice(1); if c.into() { println!("yes") } let mut n = 2u8; while Choice(n - 1).into() { n -= 1; println!("n {n}"); } println!("{}", layer::<u8>().without_time().go()); println!("{}", if !<bool as From<Choice>>::from(Choice(0)) && Choice(1).into() { 1 } else { 2 }); }
