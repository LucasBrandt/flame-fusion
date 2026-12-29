// What `format!` makes on the way is gone when it is done, also in a program that asks for capacities.
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn log(s: String) {
    println!("{s}");
}

fn main() {
    let s = String::with_capacity(9);
    println!("{}", s.capacity() >= 9);
    log(format!("{}", { let l = Loud("first"); l.0.len() } + Loud("second").0.len()));
    let kept = format!("{:>4}|{}", Loud("third").0, Loud("fourth").0);
    println!("{kept} {}", kept.capacity() >= kept.len());
}
