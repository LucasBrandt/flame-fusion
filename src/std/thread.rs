use std::time::Duration;

#[rb("sleep(Rational($1.ns, 1_000_000_000))")]
pub fn sleep(d: Duration);
