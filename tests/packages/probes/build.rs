// Asks $RUSTC to compile snippets, as build scripts do that want to know what there is.
use std::io::Write;
use std::process::{Command, Stdio};

fn compiles(code: &str) -> bool {
    let dir = std::env::var("OUT_DIR").unwrap();
    let mut rustc = Command::new(std::env::var("RUSTC").unwrap());
    rustc.args(["--crate-name", "probe", "--crate-type=lib", "--out-dir", &dir, "--emit=metadata", "-"]);
    let mut child = rustc.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(code.as_bytes()).unwrap();
    child.wait().unwrap().success()
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    for (name, code) in [
        ("has_nothing", ""),
        ("has_std", "#![allow(unused)]\nextern crate std as probe;"),
        ("has_nonesuch", "extern crate nonesuch as probe;"),
        ("has_u128", "pub type Probe = u128;"),
        ("has_u256", "pub type Probe = u256;"),
    ] {
        if compiles(code) {
            println!("cargo:rustc-cfg={}", name);
        }
    }
}
