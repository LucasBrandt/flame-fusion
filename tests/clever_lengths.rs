// Durations and unions that say how long an array is.
use std::time::Duration;
const ONE: usize = Duration::from_nanos(1_000_000_000).as_secs() as usize;
const D: Duration = Duration::from_millis(1500);
const MS: usize = D.subsec_millis() as usize / 100;
fn main() { let b = [0u8; unsafe { C.b }]; println!("{}", b.len()); const WAIT: [u8; Duration::new(2, 500_000_000).as_millis() as usize / 500] = [7; 5]; println!("{:?}", WAIT); let a = [[1u8; ONE]; MS]; println!("{:?}", a); }
union U { a: usize, b: usize }
const C: U = U { a: 10 };

