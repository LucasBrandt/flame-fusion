// exit: 1
mod app { pub mod inner { pub fn run() -> Result<(), String> { println!("ran"); Err("bad".to_string()) } } }
pub use app::inner::run as main;
