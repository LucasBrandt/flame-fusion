// The method that rustc finds, for arrays, slices, references and boxes, and for a type with two of a name.
use std::cmp::Ordering; use std::ops::*; use std::rc::Rc; use std::borrow::Cow;
#[derive(Clone, Debug)] struct N(i32);
impl N { fn max(self, o: N) -> &'static str { let _ = o; "own max" } fn min(&self, _: N) -> &'static str { "own min" } fn cmp(&self, _: &N) -> &'static str { "own cmp" } fn borrow(&self) -> i32 { 5 } fn as_ref(&self) -> i32 { 6 } fn to_string(&self) -> String { "own".into() } }
impl PartialEq for N { fn eq(&self, o: &N) -> bool { print!("eq "); self.0 == o.0 } } impl Eq for N {}
impl PartialOrd for N { fn partial_cmp(&self, o: &N) -> Option<Ordering> { print!("pc "); Some(Ord::cmp(self, o)) } fn lt(&self, o: &N) -> bool { print!("lt "); self.0 < o.0 } }
impl Ord for N { fn cmp(&self, o: &N) -> Ordering { print!("cmp "); self.0.cmp(&o.0) } fn max(self, o: N) -> N { print!("Ord::max "); if self.0 > o.0 { self } else { o } } }
impl std::fmt::Display for N { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "N{}", self.0) } }
struct Grid(Vec<i32>);
impl Index<usize> for Grid { type Output = i32; fn index(&self, i: usize) -> &i32 { print!("[u] "); &self.0[i] } }
impl Index<(usize, usize)> for Grid { type Output = i32; fn index(&self, i: (usize, usize)) -> &i32 { print!("[t] "); &self.0[i.0 * 2 + i.1] } }
impl Index<&str> for Grid { type Output = i32; fn index(&self, i: &str) -> &i32 { print!("[s] "); &self.0[i.len()] } }
impl Index<Range<usize>> for Grid { type Output = [i32]; fn index(&self, i: Range<usize>) -> &[i32] { print!("[r] "); &self.0[i] } }
impl IndexMut<usize> for Grid { fn index_mut(&mut self, i: usize) -> &mut i32 { print!("[mu] "); &mut self.0[i] } }
trait Kind { fn kind(&self) -> &'static str; fn by(self) -> &'static str where Self: Sized { "by default" } }
impl Kind for [i32] { fn kind(&self) -> &'static str { "slice" } } impl Kind for Vec<i32> { fn kind(&self) -> &'static str { "vec" } } impl<const K: usize> Kind for [i32; K] { fn kind(&self) -> &'static str { "array" } fn by(self) -> &'static str { "array by" } } impl Kind for &[i32] { fn kind(&self) -> &'static str { "&slice" } fn by(self) -> &'static str { "&slice by" } }
impl<T: Kind + ?Sized> Kind for Rc<T> { fn kind(&self) -> &'static str { "rc" } } impl<T: Kind + ?Sized> Kind for Box<T> { fn kind(&self) -> &'static str { (**self).kind() } }
impl Kind for fn(i32) -> i32 { fn kind(&self) -> &'static str { "fn" } }
impl Kind for Cow<'_, str> { fn kind(&self) -> &'static str { "cow" } } impl Kind for str { fn kind(&self) -> &'static str { "str" } } impl Kind for String { fn kind(&self) -> &'static str { "String" } }
fn all<T: Kind + ?Sized>(t: &T) -> &'static str { t.kind() }
fn top<T: Ord>(v: Vec<T>) -> Option<T> { let mut i = v.into_iter(); let f = i.next()?; Some(i.fold(f, |a, b| a.max(b))) }
fn id(x: i32) -> i32 { x }
fn main() {
    println!("{} {} {}", N(1).max(N(2)), 0, N(1).cmp(&N(2)));
    println!("{:?} {:?}", top(vec![N(1), N(3), N(2)]), std::cmp::max(N(1), N(2)));
    println!("{} {} {} {}", N(1) < N(2), N(1) <= N(2), N(1) > N(2), &N(1) < &N(2));
    println!("{:?} {}", [N(3), N(1)].iter().max(), vec![N(1)] < vec![N(2)]);
    println!("{} {} {} {}", N(1).borrow(), N(1).as_ref(), N(1).to_string(), format!("{}", N(1)));
    println!("{:?} {}", Some(N(1)).max(Some(N(4))), (N(1), 2) == (N(1), 3));
    let mut g = Grid(vec![1, 2, 3, 4]);
    println!("{} {} {} {:?}", g[1], g[(1, 0)], g["abc"], &g[1..3]);
    g[0] += 10; g[1] = g[0] * 2; println!("{:?}", g.0);
    let a = [1, 2]; let s: &[i32] = &a; let v = vec![1];
    println!("{} {} {} {} {}", a.kind(), s.kind(), v.kind(), v[..].kind(), (&s).kind());
    println!("{} {} {} {}", a.by(), s.by(), Rc::new(vec![1]).kind(), Box::new([1, 2]).kind());
    println!("{} {} {} {}", all(&a), all(s), all(&s), all(&*v));
    println!("{} {} {}", (id as fn(i32) -> i32).kind(), Cow::Borrowed("x").kind(), Cow::<str>::Owned("x".into()).to_string().kind());
    let b: Box<dyn Kind> = Box::new(vec![1]); println!("{} {}", b.kind(), all(&b));
    let r: Rc<[i32]> = Rc::from([1, 2]); println!("{} {}", r.kind(), (*r).kind());
}
