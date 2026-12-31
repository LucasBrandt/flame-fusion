pub fn hello() {
    println!("outer/inner: {} at {}:{}", module_path!(), file!(), line!());
}
