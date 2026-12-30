#![allow(deprecated)]
use std::error::Error;
use std::fmt;
#[derive(Debug)]
struct Own;
impl fmt::Display for Own {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "own")
    }
}
impl Error for Own {
    fn cause(&self) -> Option<&dyn Error> {
        None
    }
}
mod mine {
    pub trait Mine {
        fn cause(&self) -> &str {
            "mine"
        }
    }
    impl<T: ?Sized> Mine for T {}
}
fn one() {
    println!("{:?}", Own.cause());
}
fn main() {
    use mine::Mine;
    one();
    println!("{} {}", 1.cause(), "x".cause());
    println!("{:?}", Error::cause(&Own));
}
