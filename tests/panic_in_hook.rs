// exit: 134
fn main() { std::panic::set_hook(Box::new(|i| { eprintln!("hook {i}"); panic!("inside"); })); let v: Vec<i32> = vec![]; println!("{}", v[0]); }
