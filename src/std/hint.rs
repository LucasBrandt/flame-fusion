pub const fn select_unpredictable<T>(condition: bool, true_val: T, false_val: T) -> T {
    if condition { true_val } else { false_val }
}

pub const fn cold_path() {}

#[rb("raise(Rust::Panic, \"unsafe precondition(s) violated: hint::unreachable_unchecked must never be reached\")")]
pub const unsafe fn unreachable_unchecked() -> !;
