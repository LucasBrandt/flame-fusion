pub fn run() {
    println!("{}", env!("CARGO_PKG_NAME"));
    first::run();
    second::run();
    third::run();
}
