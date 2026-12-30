// `_ = x` moves nothing, and a closure that says no more of it does not take it along.
struct Loud(i32);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let mut x = Loud(1);
    let p = &raw const x;
    _ = x;
    x = Loud(2);
    println!("{} {}", unsafe { (*p).0 }, x.0);
    let look = || _ = x;
    look();
    let y = x;
    println!("moved {}", y.0);
    let pair = (Loud(3), Loud(4));
    _ = pair.0;
    let f = move || _ = pair;
    f();
    println!("called");
    let list = vec![Loud(5)];
    _ = list[0];
    _ = Loud(6);
    let b = Box::new(Loud(7));
    _ = *b;
    println!("end {}", b.0 + list[0].0);
}
