fn main() {
    let mut n = 1;
    let mut mv = move || {
        n += 1;
        n
    };
    mv();
    let mut cl = mv;
    let mut cl2 = cl;
    println!("{} {}", cl(), cl2());
    let mut a = move || {
        n += 1;
        n
    };
    let mut b = a;
    a();
    a();
    println!("{} {}", a(), b());
    let mut c = b;
    println!("{} {} {}", b(), b(), c());
}
