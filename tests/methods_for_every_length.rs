// `[T; N]: W` holds only if it does for every N, whatever N is this time: rustc looks for methods before it knows.
trait W { fn w(&self) -> String; }
impl W for i32 { fn w(&self) -> String { "i".into() } }
impl<T: W> W for [T; 2] { fn w(&self) -> String { "two".into() } }
impl<T: W> W for [T] { fn w(&self) -> String { format!("slice {}", self.first().map_or(String::new(), |x| x.w())) } }
impl<T: W, const N: usize> W for &[[T; N]] { fn w(&self) -> String { "ref".into() } }
fn a<T: W, const N: usize>(x: &[[T; N]]) -> String { x.w() }
fn b<T: W>(x: &[[T; 2]]) -> String { x.w() }
trait V { fn v(&self) -> String; }
impl V for i32 { fn v(&self) -> String { "i".into() } }
impl V for Vec<i32> { fn v(&self) -> String { "vec i32".into() } }
impl<T: V> V for [T] { fn v(&self) -> String { "slice".into() } }
impl<T> V for &[Vec<T>] { fn v(&self) -> String { "ref".into() } }
fn c<T>(x: &[Vec<T>]) -> String { x.v() }
fn d(x: &[Vec<i32>]) -> String { x.v() }
// N as a value, in a type and in a constant of another function's.
struct Row<const N: usize>([i32; N]);
impl<const N: usize> Row<N> { const TWICE: usize = N * 2; fn grow<const M: usize>(&self) -> [usize; 3] { [N, M, Self::TWICE + self.0.len()] } }
fn flag<const ON: bool, const C: char, const K: i8>() -> String { format!("{ON} {C} {}", if ON { K } else { -K }) }
fn by<T: W + Copy, const N: usize>(x: &[[T; N]]) -> String { let y: [T; N] = x[0]; format!("{} {} {}", y.len(), x.w(), [x; N].len()) }
fn main() {
    let t = [[1, 2], [3, 4]];
    println!("{} {} {}", a(&t), b(&t), by(&t));
    let t = [vec![1]];
    println!("{} {}", c(&t), d(&t));
    println!("{:?} {} {}", Row([1, 2]).grow::<5>(), flag::<true, 'x', -3>(), flag::<false, '\n', 4>());
}
