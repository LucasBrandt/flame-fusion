#[track_caller] fn f() -> String { let l = std::panic::Location::caller(); format!("{:?} {}", l.file_as_c_str(), l.file_as_c_str().count_bytes() == l.file().len()) }
fn main() { println!("{}", f()); }
