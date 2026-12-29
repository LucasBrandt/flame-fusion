use std::process::Command;
fn main() {
    // What some crates ask of the compiler while they are built.
    let out = Command::new(std::env::var("RUSTC").unwrap()).args(["--print", "target-features", "--target", "x86_64-unknown-linux-gnu"]).output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let known: Vec<&str> = text.lines().skip(1).take_while(|l| !l.trim().is_empty()).filter_map(|l| l.split_whitespace().next()).collect();
    println!("cargo:rustc-env=STORE_KNOWS={} {}", known.contains(&"avx2"), known.contains(&"no-such-thing"));
    println!("cargo:rustc-env=STORE_LINKS={}", std::env::var("CARGO_MANIFEST_LINKS").unwrap());
}
