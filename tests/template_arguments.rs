use std::time::Duration;
#[allow(clippy::all)] fn main() { let t = Duration::from_millis(1); std::thread::sleep(t * 2); std::thread::sleep(t + t); let (a, b) = (3u64, 4u64); println!("{:?} {:?} {:?} {:?}", Duration::from_millis(a + b), Duration::from_secs(a << 1), Duration::from_micros(a | b), Duration::from_nanos(a + 1)); println!("{:?}", Duration::from_millis(if a > 2 { 5 } else { 6 })); }
