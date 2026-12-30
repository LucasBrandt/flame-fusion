// A `move` closure has its own copy of a number, which is somewhere else.
fn main() {
    let mut v = 650;
    let mut f: Box<dyn FnMut(i32) -> i32> = Box::new(move |a| {
        let r = &mut v;
        *r += a;
        *r
    });
    let r = &mut v;
    *r += 1;
    println!("{} {} {}", f(6), f(1), v);
    let x = 5;
    let at = &x as *const i32 as usize;
    let c = move || &x as *const i32 as usize;
    println!("{} {}", c() == at, c() == c());
    let d = || &x as *const i32 as usize;
    println!("{}", d() == at);
    let mut n = 1;
    let mut g = move || {
        let p = &raw mut n;
        unsafe {
            *p += 1;
            *p
        }
    };
    println!("{} {} {}", g(), g(), n);
    let mut h = g;
    println!("{} {}", h(), n);
    let mut l = vec![];
    for i in 0..3 {
        l.push(move || {
            let p = &raw const i;
            unsafe { *p }
        });
    }
    println!("{:?}", l.iter().map(|f| f()).collect::<Vec<_>>());
    let mut b = Box::new(3);
    let mut k = move || {
        let p = &raw mut *b;
        unsafe {
            *p += 1;
            *p
        }
    };
    println!("{} {}", k(), k());
    std::thread::scope(|s| {
        let mut z = 1;
        s.spawn(move || {
            let p = &mut z;
            *p += 1;
            println!("{}", p);
        });
        let q = &mut z;
        *q += 10;
        println!("{}", z);
    });
}
