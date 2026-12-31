pub fn hello() {
    println!("flat/child: {} at {}:{}", module_path!(), file!(), line!());
}
