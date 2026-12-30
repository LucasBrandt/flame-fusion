struct D(u32, String);
impl Drop for D {
    fn drop(&mut self) {
        print!("d{} ", self.0);
    }
}
fn eat<T>(_: T) {}
fn main() {
    let c = std::env::args().count() > 5;
    let mut x = D(1, "a".into());
    let p = &raw mut x;
    if c {
        eat(x);
        x = D(2, "b".into());
    }
    unsafe {
        println!("{} {}", (*p).0, p == &raw mut x);
    }
    eat(x);
    x = D(3, "c".into());
    unsafe {
        println!("{} {}", (*p).0, p == &raw mut x);
    }
    if !c {
        eat(x);
    }
    x = D(4, "c".into());
    unsafe {
        println!("{} {}", (*p).0, p == &raw mut x);
    }
    if c {
        eat(x);
    }
    x = D(5, "c".into());
    unsafe {
        println!("{} {}", (*p).0, p == &raw mut x);
    }
    for i in 6..9 {
        let y = x;
        x = D(i, y.1.clone());
        unsafe {
            println!("{} {}", (*p).0, p == &raw mut x);
        }
    }
    let f = move || x.0;
    println!("{}", f());
    x = D(10, "e".into());
    unsafe {
        println!("{} {} {}", f(), (*p).0, p == &raw mut x);
    }
    eat(x);
}
