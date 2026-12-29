// What a program that runs beside others can tell: when its lines arrive, how a signal ends it, and what
// happens when nobody reads what it prints.
use std::io::{pipe, BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

struct Loud;

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped");
        eprintln!("dropped");
    }
}

fn main() {
    let me = std::env::args().next().unwrap();
    match std::env::args().nth(1).as_deref() {
        Some("mixed") => {
            println!("one");
            eprintln!("two");
            print!("three ");
            eprintln!("four");
            println!("five");
            eprintln!("six");
            write!(std::io::stdout(), "seven\neight").unwrap();
            eprintln!("nine");
            print!("{}", "x".repeat(1100));
            eprintln!("ten");
            print!("eleven");
            std::io::stdout().flush().unwrap();
            eprintln!("twelve");
            print!("last");
            let _ = std::panic::catch_unwind(|| panic!("panicked"));
        }
        Some("waits") => {
            let _loud = Loud;
            println!("ready");
            print!("not yet");
            std::io::stdin().read_line(&mut String::new()).unwrap();
            println!("never");
        }
        Some("talks") => {
            for i in 0..1_000_000 {
                println!("{}", i);
            }
        }
        _ => {
            let (mut all, w) = pipe().unwrap();
            let mut c = Command::new(&me).arg("mixed").stdout(w.try_clone().unwrap()).stderr(w).spawn().unwrap();
            let mut text = String::new();
            all.read_to_string(&mut text).unwrap();
            for line in text.lines() {
                println!("{}", if line.starts_with("thread") { "thread" } else { line });
            }
            println!("{}", c.wait().unwrap());

            for signal in ["TERM", "INT", "HUP"] {
                let mut c = Command::new(&me).arg("waits").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
                let mut out = BufReader::new(c.stdout.take().unwrap());
                let mut line = String::new();
                out.read_line(&mut line).unwrap(); // before the program is over, or this would wait forever
                Command::new("kill").args([format!("-{}", signal), c.id().to_string()]).status().unwrap();
                println!("{:?} {}", line, c.wait().unwrap());
                out.read_to_string(&mut line).unwrap();
                let mut log = String::new();
                c.stderr.take().unwrap().read_to_string(&mut log).unwrap();
                println!("{:?} {:?}", line, log);
            }

            let mut c = Command::new(&me).arg("talks").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            let mut line = String::new();
            BufReader::new(c.stdout.take().unwrap()).read_line(&mut line).unwrap();
            let mut log = String::new();
            c.stderr.take().unwrap().read_to_string(&mut log).unwrap();
            println!("{:?} {:?} {}", line, log.lines().nth(2), c.wait().unwrap());
        }
    }
}
