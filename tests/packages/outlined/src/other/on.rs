#![cfg(all())]
pub fn hello() {
    println!("on: {} at {}:{}", module_path!(), file!(), line!());
}
