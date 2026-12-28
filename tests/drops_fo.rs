struct D(&'static str);
impl Drop for D { fn drop(&mut self) { print!("-{} ", self.0); } }
fn run<F: FnOnce() -> i32>(f: F) { let n = f(); println!("after {}", n); }
fn runs<F: Fn() -> i32>(f: F) { let n = f(); println!("after {}", n); }
fn make(d: D) -> impl FnOnce() -> i32 { move || { let _a = &d; 1 } }
fn boxed(d: D) -> Box<dyn FnOnce() -> i32> { Box::new(move || { let _a = &d; 2 }) }
fn main() {
    let d = D("a"); run(move || { let _a = &d; 0 }); println!("|");
    let d = D("b"); runs(move || { let _a = &d; 0 }); println!("|");
    let f = make(D("c")); let n = f(); println!("{} |", n);
    println!("{} |", make(D("d"))());
    let f = boxed(D("e")); println!("{} |", f());
    let v: Vec<Box<dyn FnOnce() -> i32>> = vec![boxed(D("f")), boxed(D("g"))]; for f in v { println!("{} ;", f()); } println!("|");
    let o = Some(make(D("h"))); println!("{:?} |", o.map(|f| f()));
}
