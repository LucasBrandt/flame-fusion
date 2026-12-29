pub fn name() -> String { let dyn = 2; format!("{} {} {}", env!("CARGO_PKG_NAME"), cfg!(feature = "x"), dyn) }
