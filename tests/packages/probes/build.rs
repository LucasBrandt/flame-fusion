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
    let version = |var: &str| {
        let out = Command::new(std::env::var(var).unwrap()).arg("--version").output().unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let (rustc, rustdoc) = (version("RUSTC"), version("RUSTDOC"));
    let numbers: Vec<Option<&str>> = [&rustc, &rustdoc].map(|v| v.split(' ').nth(1)).to_vec();
    println!("cargo:rustc-env=TOOLS={} {} {}", rustc.split(' ').next().unwrap(), rustdoc.split(' ').next().unwrap(), numbers[0] == numbers[1]);
}
