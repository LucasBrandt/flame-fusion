//# rustc-demangle = "0.1"
use rustc_demangle::{demangle, try_demangle};
fn main() {
    println!("{} {}", demangle("_ZN4testE"), demangle("_ZN3foo3barE"));
    println!("{} {:#}", demangle("_ZN3foo17h05af221e174051e9E"), demangle("_ZN3foo17h05af221e174051e9E"));
    println!("{} {:?}", demangle("_RNvC6_123foo3bar"), try_demangle("foo").is_err());
    println!("{}", demangle("_RNvMsr_NtCs3ssYzQotkvD_3std4pathNtB5_7PathBuf3newCs15kBYyAo9fc_7mycrate"));
    println!("{}", demangle("_ZN71_$LT$Test$u20$$u2b$$u20$$u27$static$u20$as$u20$foo..Bar$LT$Test$GT$$GT$3barE"));
}
