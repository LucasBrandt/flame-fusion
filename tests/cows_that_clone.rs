// What a Cow clones, with a Clone that is heard: only what it owns.
use std::borrow::Cow;
struct N(i32); impl Clone for N { fn clone(&self) -> N { print!("clone{} ", self.0); N(self.0 + 1) } }
fn main() { let n = N(1); let mut c = Cow::Borrowed(&n); c.to_mut().0 += 10; println!("{}", c.0); let o = Cow::Borrowed(&n).into_owned(); println!("{}", o.0); let v = [N(5)]; let mut c: Cow<[N]> = Cow::Borrowed(&v); println!("{}", c.to_mut()[0].0); let w = Cow::Borrowed(&v[..]).into_owned(); println!("{}", w[0].0); let d = Cow::<N>::Owned(N(7)).clone(); println!("{}", d.0); let q: Vec<N> = vec![Cow::Borrowed(&n)].into_iter().map(Cow::into_owned).collect(); println!("{}", q[0].0); let e: Cow<N> = Cow::Borrowed(&n); let e2 = e.clone(); println!("{}", e2.0); }
