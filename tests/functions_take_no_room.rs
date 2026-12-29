// Functions kept in tuples and structs have no size, so all of them are in one place; still each is itself.
trait Step {
    fn step(&mut self, x: i32) -> Option<i32>;
}
impl<F: FnMut(i32) -> Option<i32>> Step for F {
    fn step(&mut self, x: i32) -> Option<i32> {
        self(x)
    }
}
struct Both<A, B> {
    first: A,
    second: B,
}
trait Pick {
    fn pick(&mut self, x: i32) -> Option<i32>;
}
impl<A: Step, B: Step> Pick for (A, B) {
    fn pick(&mut self, x: i32) -> Option<i32> {
        self.0.step(x).or_else(|| self.1.step(x))
    }
}
impl<A: Step, B: Step> Pick for Both<A, B> {
    fn pick(&mut self, x: i32) -> Option<i32> {
        match self.first.step(x) {
            None => self.second.step(x),
            r => r,
        }
    }
}
fn never(_: i32) -> Option<i32> {
    None
}
fn double(x: i32) -> Option<i32> {
    Some(x * 2)
}
fn unit(x: &mut ()) -> &mut () {
    x
}
fn main() {
    println!("{} {}", std::mem::size_of_val(&(never, double)), std::mem::size_of_val(&never));
    println!("{:?} {:?}", (never, double).pick(4), (double, never).pick(5));
    println!("{:?} {:?}", (never, never).pick(4), (|x: i32| Some(x + 1), double).pick(6));
    println!("{:?}", Both { first: never, second: double }.pick(7));
    let mut t = ((), 5, ());
    unit(&mut t.0);
    let (a, b) = (&raw const t.0 as usize, &raw const t as usize);
    println!("{} {:?}", a - b < 8, t);
}
