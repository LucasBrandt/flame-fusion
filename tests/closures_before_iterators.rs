// The closures that adapters have go into the one that their iterator is folded with, and so before that iterator.
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
struct Own { n: u32, d: u32 }
impl Drop for Own { fn drop(&mut self) { print!("~own{} ", self.d); } }
impl Iterator for Own { type Item = u32; fn next(&mut self) -> Option<u32> { if self.n == 0 { None } else { self.n -= 1; Some(self.n) } } 
  #[cfg(any())] fn fold<B, F: FnMut(B, u32) -> B>(mut self, init: B, mut f: F) -> B { let mut acc = init; while let Some(x) = self.next() { acc = f(acc, x); } acc } }
impl DoubleEndedIterator for Own { fn next_back(&mut self) -> Option<u32> { self.next() } }
fn it(d: u32) -> Own { Own { n: 3, d } }
fn t<R: std::fmt::Debug>(what: &str, f: impl FnOnce() -> R + std::panic::UnwindSafe) { print!("{what}: "); println!("= {:?}", std::panic::catch_unwind(f).ok()); }
fn val(d: &D) -> u32 { d.0 }
fn main() {
    std::panic::set_hook(Box::new(|_| print!("!")));
    t("map", || { let a = D(1); it(9).map(move |x| x + val(&a)).sum::<u32>() });
    t("map map", || { let a = D(1); let b = D(2); it(9).map(move |x| x + val(&a)).map(move |x| x + val(&b)).count() });
    t("filter", || { let a = D(1); let b = D(2); it(9).filter(move |x| *x == val(&a)).map(move |x| x + val(&b)).count() });
    t("filter 2", || { let a = D(1); let b = D(2); it(9).map(move |x| x + val(&a)).filter(move |x| *x == val(&b)).count() });
    t("filter 3", || { let a = D(1); let b = D(2); it(9).map(move |x| x + val(&a)).filter(move |x| *x == val(&b)).max() });
    t("filter_map", || { let a = D(1); let b = D(2); it(9).filter_map(move |x| Some(x + val(&a))).inspect(move |x| print!("{} ", val(&b))).last() });
    t("collect", || { let a = D(1); let b = D(2); it(9).map(move |x| x + val(&a)).map(move |x| x + val(&b)).collect::<Vec<_>>() });
    t("min", || { let a = D(1); let b = D(2); it(9).map(move |x| x + val(&a)).map(move |x| x + val(&b)).min() });
    t("take", || { let a = D(1); let b = D(2); it(8).map(move |x| x + val(&a)).take(2).map(move |x| x + val(&b)).sum::<u32>() });
    t("skip", || { let a = D(1); let b = D(2); it(8).map(move |x| x + val(&a)).skip(1).map(move |x| x + val(&b)).sum::<u32>() });
    t("take_while", || { let a = D(1); let b = D(2); it(8).take_while(move |x| *x != val(&a)).map(move |x| x + val(&b)).sum::<u32>() });
    t("skip_while", || { let a = D(1); let b = D(2); it(8).skip_while(move |x| *x != val(&a)).map(move |x| x + val(&b)).sum::<u32>() });
    t("scan", || { let a = D(1); let b = D(2); it(8).scan(0, move |s, x| { *s += x + val(&a); Some(*s) }).map(move |x| x + val(&b)).sum::<u32>() });
    t("rev", || { let a = D(1); let b = D(2); it(8).map(move |x| x + val(&a)).rev().map(move |x| x + val(&b)).sum::<u32>() });
    t("enumerate", || { let a = D(1); let b = D(2); it(8).map(move |x| x + val(&a)).enumerate().map(move |(i, x)| x + val(&b)).sum::<u32>() });
    t("zip", || { let a = D(1); let b = D(2); it(8).map(move |x| x + val(&a)).zip(it(9).map(move |x| x + val(&b))).map(|(x, y)| x + y).sum::<u32>() });
    t("panic", || { let a = D(1); let b = D(2); it(9).map(move |x| if x == val(&a) { panic!() } else { x }).map(move |x| x + val(&b)).count() });
    t("panic 2", || { let a = D(1); let b = D(2); it(9).map(move |x| x + val(&a)).map(move |x| if x == val(&b) { panic!() } else { x }).count() });
    t("panic v", || { let a = D(1); let b = D(2); vec![D(5), D(6), D(7)].into_iter().map(move |x| x.0 + val(&a)).map(move |x| if x == val(&b) + 5 { panic!() } else { x }).count() });
    t("panic c", || { let a = D(1); let b = D(2); vec![D(5), D(6), D(7)].into_iter().map(move |x| x.0 + val(&a)).map(move |x| if x == val(&b) + 5 { panic!() } else { x }).collect::<Vec<_>>().len() });
    t("any", || { let a = D(1); let b = D(2); it(9).map(move |x| x + val(&a)).any(move |x| x == val(&b)) });
}
