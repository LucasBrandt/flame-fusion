// Methods that std's types do not have, whatever a compiler has added for its own use.
use std::fs::{File, OpenOptions};
use std::process::{Command, ExitStatus, Stdio};

trait Extra {
    fn handle(&self) -> i32;
    fn stat(&self) -> i32 {
        self.handle() + 1
    }
}

impl Extra for File {
    fn handle(&self) -> i32 {
        7
    }
}

trait Made {
    fn of_handle(x: i32) -> i32 {
        x * 2
    }
    fn raw(&self) -> &'static str {
        "raw"
    }
}

impl Made for Stdio {}
impl Made for ExitStatus {}

trait Setting {
    fn set_unix_mode(&mut self, mode: u32) -> u32 {
        mode
    }
    fn set_arg0(&mut self, name: &str) -> String {
        name.to_uppercase()
    }
}

impl Setting for OpenOptions {}
impl Setting for Command {}

fn main() {
    let f = File::open("/dev/null").unwrap();
    println!("{} {}", f.handle(), f.stat());
    println!("{} {}", Stdio::of_handle(3), ExitStatus::default().raw());
    println!("{} {}", OpenOptions::new().set_unix_mode(5), Command::new("x").set_arg0("abc"));
}
