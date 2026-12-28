use std::io;
use std::time::Duration;

#[rb("sleep(Rational($1.ns, 1_000_000_000))")]
pub fn sleep(d: Duration);

#[rb("Ok[Rust::Sys.cores]")]
pub fn available_parallelism() -> io::Result<usize>;

impl Builder {
    fn spawn<T, F: Fn() -> T>(self, f: F) -> io::Result<JoinHandle<T>>;
}
