// exit: 134
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn inner(n: i32) -> i32 { let _d = D("inner"); let v = [1, 2, 3]; v[n as usize] / (n - 2) }
extern "C" fn keeps(n: i32) -> i32 {
    let _a = D("keeps");
    let r = std::panic::catch_unwind(|| inner(2)).unwrap_or(-7);
    if n == 0 { return r; }
    let x = inner(n);
    x + r
}
extern "C-unwind" fn passes(n: i32) -> i32 { let _a = D("passes"); inner(n) }
extern "Rust" fn plain(n: i32) -> i32 { inner(n) }
struct S;
impl S { extern "C" fn m(&self, n: i32) -> Option<i32> { let e = Some(inner(n))?; Some(e + 1) } }
fn main() {
    println!("{} {}", keeps(0), keeps(1));
    println!("{:?} {:?}", S.m(1), S.m(0));
    println!("{}", std::panic::catch_unwind(|| passes(5)).is_err());
    println!("{}", std::panic::catch_unwind(|| plain(5)).is_err());
    let _e = D("main");
    println!("{}", std::panic::catch_unwind(|| keeps(3)).is_err());
}
