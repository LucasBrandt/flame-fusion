struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } } #[derive(Clone, Copy)] struct W<T>(T);
fn mk(d: D) -> W<impl Fn() -> usize> { W(move || d.0.len()) } fn run<F: Fn() -> usize>(w: W<F>) -> usize { (w.0)() }
fn main() { { let w = mk(D("a")); println!("{}", (w.0)()); } println!("-"); println!("{}", run(mk(D("bb")))); println!("-"); let c = W(|| 4); println!("{} {}", run(c), run(c)); let w = mk(D("ccc")); let v = w; println!("{}", (v.0)()); println!("end"); }
