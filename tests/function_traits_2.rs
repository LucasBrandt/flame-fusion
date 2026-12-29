trait H: Fn(i32) -> i32 { fn name(&self) -> String { format!("h{}", self(1)) } } impl<T: Fn(i32) -> i32> H for T {}
fn main() { let q: Box<dyn H> = Box::new(|x| -x); println!("{}", q.name()); let r: Box<dyn H> = Box::new(|x| x - 5); println!("{}", r.name()); println!("{}", (|x: i32| x).name()); }
