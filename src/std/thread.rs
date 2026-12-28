use std::io;
use std::num::NonZero;
use std::time::{Duration, Instant};

#[rb("sleep(Rational($1.ns, 1_000_000_000))")]
pub fn sleep(d: Duration);

pub fn sleep_ms(ms: u32) {
    sleep(Duration::from_millis(ms as u64));
}

pub fn sleep_until(deadline: Instant) {
    if let Some(d) = deadline.checked_duration_since(Instant::now()) {
        sleep(d);
    }
}

#[rb("Rust::ThreadHandle.current.park(Rational($1.ns, 1_000_000_000))")]
pub fn park_timeout(d: Duration);

#[rb("Ok[Std::NonZero[Rust::Sys.cores]]")]
pub fn available_parallelism() -> io::Result<NonZero<usize>>;

impl Builder {
    fn spawn<T, F: Fn() -> T>(self, f: F) -> io::Result<JoinHandle<T>>;
    #[rb("$0.spawn")] fn spawn_unchecked<T, F: Fn() -> T>(self, f: F) -> io::Result<JoinHandle<T>>;
    fn spawn_scoped<T, F: Fn() -> T>(self, scope: &Scope, f: F) -> io::Result<JoinHandle<T>>;
}
