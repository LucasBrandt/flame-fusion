fn both<R>(mut p: impl FnMut(&str) -> Option<u8>, mut d: impl FnMut(&str) -> R, mut f: impl FnMut(u8) -> R) -> impl FnMut(&str) -> R { move |i| p(i).map_or_else(|| d(i), &mut f) }
fn more() {
    let mut n = 0;
    let mut g = both(|s| s.len().try_into().ok().filter(|n| *n > 1), |s| s.len() as i32 * 100, |x| { n += 1; x as i32 + n });
    println!("{} {} {}", g("abc"), g("a"), g("abcd"));
    let mut k = 5; let mut h = |x: i32| { k += x; k };
    let v: Vec<i32> = [1, 2].into_iter().map(&mut h).collect(); println!("{v:?} {}", h(1));
    let p = &k as *const i32 as usize; println!("{}", p % 4);
}
fn ap<F: FnMut(i32) -> i32>(mut f: F) -> i32 { f(1) + f(2) }
fn dy(f: &mut dyn FnMut(i32) -> i32) -> i32 { f(3) + ap(f) }
struct M<F: FnMut(i32) -> i32> { f: F }
impl<F: FnMut(i32) -> i32> M<F> { fn go(&mut self) -> i32 { (self.f)(1) + ap(&mut self.f) } }
fn main() {
    more();
    let mut k = 5; let mut h = |x: i32| { k += x; k };
    println!("{}", ap(&mut h)); println!("{}", dy(&mut h));
    let mut m = M { f: &mut h }; println!("{}", m.go()); let mut b: Box<dyn FnMut(i32) -> i32> = Box::new(|x| x * 2);
    println!("{} {}", ap(&mut b), ap(&mut *b)); println!("{}", ap(b)); println!("{}", M { f: |x| x }.go());
    println!("{}", std::mem::size_of_val(&k)); let p = &k as *const i32; println!("{}", unsafe { *p });
}
