trait Handler { fn handle(&mut self, x: i32) -> i32; fn name(&self) -> String { "anon".into() } }
impl<F: FnMut(i32) -> i32> Handler for F { fn handle(&mut self, x: i32) -> i32 { self(x) } }
fn run(mut h: impl Handler, x: i32) -> String { format!("{}={}", h.name(), h.handle(x)) }
fn main() {
    let mut total = 0;
    println!("{}", run(|x| { total += x; total }, 3));
    let mut v: Vec<Box<dyn Handler>> = vec![Box::new(|x| x + 1)];
    println!("{}", v[0].handle(2));
}
