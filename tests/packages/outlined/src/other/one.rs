pub fn hello() {
    println!("other/one: {} at {}:{}", module_path!(), file!(), line!());
}
