// exit: b4
use std::process::{Command, self}; use std::io::{self, Write}; use std::thread; use std::time::Duration;
fn main() { print!("partial "); Command::new("echo").arg("child").status().unwrap(); println!("rest"); print!("prompt> "); io::stdout().flush().unwrap(); Command::new("echo").arg("two").status().unwrap(); let mut c = Command::new("sh").args(["-c", "sleep 0.05; echo late"]).spawn().unwrap(); println!("early"); thread::sleep(Duration::from_millis(120)); println!("after"); c.wait().unwrap(); print!("{}", "é".repeat(700)); Command::new("echo").arg("three").status().unwrap();
 let a: Vec<String> = std::env::args().collect(); if a.len() > 1 { print!("gone"); process::abort(); } print!("a\nb"); process::exit(4); }
