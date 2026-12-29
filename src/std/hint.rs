pub const fn cold_path() {}

#[rb("raise(Rust::Panic, \"unsafe precondition(s) violated: hint::unreachable_unchecked must never be reached\")")]
pub const unsafe fn unreachable_unchecked() -> !;
