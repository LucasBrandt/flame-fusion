pub const SIZE: usize = 3;
pub fn hello() {
    println!("module: {} at {}:{}", module_path!(), file!(), line!());
}
