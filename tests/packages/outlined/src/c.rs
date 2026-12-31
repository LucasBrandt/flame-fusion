pub fn hello() {
    println!("c: {} at {}:{}", module_path!(), file!(), line!());
}
