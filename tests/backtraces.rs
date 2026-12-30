// What RUST_BACKTRACE=1 says about the program's own functions: their names, in order, without type arguments. What
// is between them is std's.
use std::backtrace::{Backtrace, BacktraceStatus};
use std::fmt;
use std::process::Command;

mod shapes {
    pub struct Square<T>(pub T);
    pub trait Area {
        fn area(&self) -> i32;
        fn twice(&self) -> i32 {
            self.area() * 2
        }
    }
    impl<T: Copy + Into<i32>> Square<T> {
        pub fn new(side: T) -> Self {
            Square(side)
        }
        pub fn with<R>(&self, f: impl Fn(i32) -> R) -> R {
            for i in 0..3 {
                if i == 2 {
                    return f(self.0.into());
                }
            }
            unreachable!()
        }
    }
    impl Area for Square<i32> {
        fn area(&self) -> i32 {
            side(self.0)
        }
    }
    impl<T: Area> Area for Vec<T> {
        fn area(&self) -> i32 {
            let mut sum = 0;
            for x in self {
                sum += x.twice();
            }
            sum
        }
    }
    pub fn side(n: i32) -> i32 {
        let table = vec![1, 2, 3];
        table[n as usize]
    }
    pub mod inner {
        impl super::Square<u8> {
            pub fn fail(self) {
                fn nested(n: u8) {
                    None::<u8>.expect(&n.to_string());
                }
                nested(self.0)
            }
        }
    }
}
use shapes::{Area, Square};

struct Loud;
impl fmt::Display for Loud {
    fn fmt(&self, _: &mut fmt::Formatter) -> fmt::Result {
        panic!("loud")
    }
}
struct Traced;
impl Drop for Traced {
    fn drop(&mut self) {
        println!("{}", Backtrace::force_capture());
    }
}
fn generic<T: fmt::Display>(t: T) -> usize {
    let _traced = Traced;
    t.to_string().len()
}
fn countdown(n: u32) {
    if n == 0 {
        let v: Vec<u32> = Vec::new();
        assert!(!v.is_empty());
    }
    [n].iter().for_each(|x| countdown(x - 1));
}
fn call(f: &dyn Fn(i32) -> i32) -> i32 {
    f(7)
}

fn run(which: &str) {
    match which {
        "bounds" => drop(Square::new(4).with(|x| shapes::side(x))),
        "traits" => drop(vec![Square(1), Square(9)].area()),
        "module" => Square(200u8).fail(),
        "display" => drop(generic(Loud)),
        "recursion" => countdown(2),
        "closures" => {
            // Those in a macro get their numbers after all the others.
            println!("{}", [1].iter().map(|x| x + 1).count());
            let outer = |n: i32| {
                let inner = |m: i32| 10 / (m - 7);
                loop {
                    if n > 0 {
                        break inner(n);
                    }
                }
            };
            println!("{}", vec![call(&outer)].iter().filter(|x| **x > 0).count());
        }
        "thread" => {
            let r = std::thread::spawn(|| shapes::side(3)).join();
            println!("{}", r.is_err());
        }
        "caught" => {
            let r = std::panic::catch_unwind(|| {
                let c = std::cell::RefCell::new(1);
                let _a = c.borrow_mut();
                *c.borrow_mut() += 1;
            });
            println!("{}", r.is_err());
        }
        "hook" => {
            std::panic::set_hook(Box::new(|info| println!("{}\n{}", info, Backtrace::force_capture())));
            shapes::side(5);
        }
        _ => unreachable!("{}", which),
    }
}

// `<a::B<C> as D<E>>::f::<G>` is `<a::B as D>::f`, and `a[0123]::f` is `a::f`.
fn bare(name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    let mut hash = false;
    let mut before = ' ';
    for (i, c) in name.chars().enumerate() {
        if c == '<' && i > 0 {
            depth += 1;
        } else if c == '>' && before != '-' && depth > 0 {
            depth -= 1;
        } else if depth == 0 && (hash || c == '[' && before.is_alphanumeric()) {
            hash = c != ']';
        } else if depth == 0 {
            out.push(c);
        }
        before = c;
    }
    out.trim_end_matches("::").to_string()
}

// Is that a function of ours, and what is it called? A default method of a trait has the type's name here, too.
fn own(name: &str) -> Option<String> {
    let name = bare(name);
    let last = name.split(" as ").last()?;
    let ours = last.trim_start_matches('<').starts_with("backtraces::");
    if ours {
        return Some(last.to_string());
    }
    let written = [">::fmt", ">::drop"].iter().any(|m| name.ends_with(m)) && name.starts_with("<backtraces::");
    written.then_some(name)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        return run(&args[1]);
    }
    println!("{:?} {}", Backtrace::disabled(), Backtrace::disabled().status() == BacktraceStatus::Disabled);
    for which in ["bounds", "traits", "module", "display", "recursion", "closures", "thread", "caught", "hook"] {
        for style in ["0", "1", "full"] {
            let out = Command::new(std::env::current_exe().unwrap()).arg(which).env("RUST_BACKTRACE", style).output().unwrap();
            println!("== {} {} {}", which, style, out.status.code().unwrap());
            for text in [&out.stdout, &out.stderr] {
                let text = String::from_utf8_lossy(text);
                println!("traces: {}", text.matches("stack backtrace:").count());
                for line in text.lines() {
                    let Some((n, name)) = line.split_once(": ") else {
                        if line.starts_with("note") {
                            println!("{}", line);
                        }
                        continue;
                    };
                    if let (Ok(_), Some(name)) = (n.trim().parse::<u32>(), own(name.split(" - ").last().unwrap())) {
                        println!("   {}", name);
                    }
                }
            }
        }
    }
}
