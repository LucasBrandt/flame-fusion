// A trait of the program's with a `fmt` of its own, for types that a `T: Debug` may be.
use std::fmt;

trait Smart: fmt::Display {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "smart {}", self)
    }
}

impl Smart for u32 {}
impl Smart for String {}

struct Plain<T>(T);

impl<T: fmt::Debug> fmt::Debug for Plain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: fmt::LowerHex> fmt::LowerHex for Plain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (&self.0).fmt(f)
    }
}

struct Shown<T>(T);

impl<T: Smart> fmt::Display for Shown<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Smart::fmt(&self.0, f)
    }
}

mod by_name {
    pub trait Smart {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
    }
    impl Smart for u32 {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("by name")
        }
    }
    pub struct Shown<T>(pub T);
    impl<T: Smart> std::fmt::Display for Shown<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.0.fmt(f)
        }
    }
}

fn main() {
    println!("{:?} {:05?} {:x}", Plain(7u32), Plain(8u32), Plain(255u32));
    println!("{:?}", Plain(String::from("a\"b")));
    println!("{} {}", Shown(7u32), Shown(String::from("s")));
    println!("{}", by_name::Shown(3u32));
}
