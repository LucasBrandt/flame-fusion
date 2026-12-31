//! Tries to get out of the sandbox: when it is built, from a macro, and when it runs. See dev/sandbox/check.
mod escape;

fn main() {
    println!("build script: {}", env!("BUILD"));
    println!("macro: {}", macros::escape!());
    println!("program: {}", escape::all());
}
