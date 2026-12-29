// A closure without variables of its own can be handed out again and again; one with them is copied.
struct Loud(&'static str);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn twice<F: FnMut() -> i32>(mut f: F) -> i32 {
    f() + f()
}

fn apply(f: impl Fn(i32) -> i32, n: i32) -> i32 {
    f(n)
}

fn main() {
    let base = 10;
    let plain = |n: i32| n + base;
    for i in 0..3 {
        println!("{}", apply(plain, i));
    }
    println!("{}", match base {
        10 => apply(plain, 1),
        _ => apply(plain, 2),
    });
    let mut count = 0;
    let counter = move || {
        count += 1;
        count
    };
    println!("{} {} {}", twice(counter), twice(counter), count);
    {
        let plain = {
            let mut n = 5;
            move || {
                n += 1;
                n
            }
        };
        println!("{} {}", twice(plain), twice(plain));
    }
    let loud = Loud("a");
    let once = move || loud.0.len() as i32;
    println!("{}", twice(once));
    let plain = |s: &str| s.len();
    println!("{:?}", ["a", "bc"].iter().map(|s| plain(s)).chain(["def"].iter().map(|s| plain(s))).collect::<Vec<_>>());
}
