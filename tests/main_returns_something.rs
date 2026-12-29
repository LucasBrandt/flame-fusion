// exit: 1
// main says only that what it returns can be reported.
fn main() -> impl std::process::Termination { println!("x"); if true { Err::<(), _>("bad\nthing") } else { Ok(()) } }
