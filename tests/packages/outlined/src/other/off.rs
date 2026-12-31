#![cfg(any())]
pub fn hello() {
    println!("WRONG: {} at {}:{}", module_path!(), file!(), line!());
}
