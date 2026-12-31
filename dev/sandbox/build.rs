#[path = "src/escape.rs"]
mod escape;

fn main() {
    println!("cargo:rustc-env=BUILD={}", escape::all());
}
