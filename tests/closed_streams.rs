// A program started without stdin, stdout or stderr does its work all the same. One whose reader has gone panics.
use std::io::Read;
use std::process::{exit, Command};

fn child() {
    eprintln!("to stderr");
    println!("to stdout");
    let mut s = String::new();
    let n = std::io::stdin().read_to_string(&mut s);
    eprintln!("{:?} {}", n, std::panic::catch_unwind(|| println!("again")).is_ok());
    exit(3);
}

fn main() {
    if std::env::args().count() > 1 {
        return child();
    }
    let me = std::env::current_exe().unwrap();
    for how in ["</dev/null", "</dev/null >&-", "<&-", "</dev/null 2>&-", "<&- >&- 2>&-", "</dev/null 1</dev/null", "</dev/null | true"] {
        let start = if how.ends_with("true") { "sleep 0.2; " } else { "" };
        let line = format!("run() {{ {start}if [ -x \"$0\" ]; then \"$0\" child; else ruby \"$0\" child; fi; echo $? >&3; }}; exec 3>&1; run {how}");
        let out = Command::new("sh").arg("-c").arg(line).arg(&me).output().unwrap();
        let err = String::from_utf8(out.stderr).unwrap();
        let broken = err.contains("failed printing to stdout: Broken pipe (os error 32)");
        println!("{how}: {:?} {}", String::from_utf8(out.stdout).unwrap(), if broken { "broken pipe" } else { &err });
    }
}
