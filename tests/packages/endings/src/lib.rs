// Tests that return other things than ().
use std::process::{ExitCode, Termination};
struct Mine(u8);
impl Termination for Mine { fn report(self) -> ExitCode { println!("reporting"); ExitCode::from(self.0) } }
#[test] fn code_ok() -> ExitCode { ExitCode::SUCCESS }
#[test] fn res_ok() -> Result<(), String> { Ok(()) }
#[test] fn mine_ok() -> Mine { Mine(0) }
#[test] fn hidden_ok() -> impl Termination { Mine(0) }
