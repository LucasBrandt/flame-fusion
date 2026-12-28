struct D(&'static str); impl Drop for D { fn drop(&mut self) { print!("-{} ", self.0); } }
fn keep<F: FnOnce(i32)>(f: F, run: bool) { if run { f(1) } println!("done"); }
fn main() { let a = D("a"); keep(|_| drop(a), false); let b = D("b"); keep(|_| drop(b), true); let c = D("c"); let f = |_: i32| { let _x = c; }; println!("made"); drop(f); println!("end"); let e = D("e"); let g = |n: i32| { if n > 0 { drop(e); } }; g(0); println!("fin"); }
