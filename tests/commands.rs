// exit: 42
use std::io::{self, prelude::*, BufReader};
use std::process::{Command, ExitCode, Stdio, Child};
use std::collections::HashMap;
fn sh(s: &str) -> Command { let mut c = Command::new("sh"); c.arg("-c").arg(s); c }
struct Kill(Child);
impl Drop for Kill { fn drop(&mut self) { let _ = self.0.kill(); println!("{:?}", self.0.wait().unwrap()); } }
fn main() -> ExitCode {
    let o = sh("echo out; echo err >&2; exit 3").output().unwrap();
    println!("{:?} {} {:?}", o, o.status, o.status.code());
    println!("{}", String::from_utf8_lossy(&o.stdout).trim());
    let s = sh("exit 0").status().unwrap(); println!("{} {:?}", s.success(), s);
    let mut c = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    { let mut i = c.stdin.take().unwrap(); write!(i, "a\nb\n").unwrap(); i.write_all(b"c").unwrap(); }
    let r = BufReader::new(c.stdout.take().unwrap()); for l in r.lines() { println!("> {}", l.unwrap()); }
    println!("{:?}", c.wait().unwrap().code());
    let mut c = Command::new("tr"); c.args(["a-z", "A-Z"]).stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut ch = c.spawn().unwrap(); ch.stdin.as_mut().unwrap().write_all(b"hello").unwrap(); println!("{}", String::from_utf8(ch.wait_with_output().unwrap().stdout).unwrap());
    println!("{:?}", c);
    let e = Command::new("/no/such").arg("x").spawn().unwrap_err(); println!("{e} {:?}", e.kind());
    let mut c = sh("printf %s \"$FOO-$BAR\"; pwd"); c.env("FOO", "1").env_remove("BAR").current_dir("/"); println!("{:?}", c); println!("{:?}", c.output().unwrap());
    let mut c = Command::new("env"); c.env_clear().envs([("A", "1"), ("B", "2")]); println!("{}", String::from_utf8(c.output().unwrap().stdout).unwrap());
    println!("{:?} {:?} {:?}", c.get_program(), c.get_envs().collect::<Vec<_>>(), sh("x").get_args().collect::<Vec<_>>());
    let k = Kill(Command::new("sleep").arg("30").spawn().unwrap()); drop(k);
    let mut ch = sh("sleep 0.05; kill -TERM $$").spawn().unwrap(); println!("{:?}", ch.try_wait().unwrap()); println!("{}", ch.wait().unwrap());
    let a = sh("echo piped data").stdout(Stdio::piped()).spawn().unwrap();
    let b = Command::new("wc").arg("-w").stdin(a.stdout.unwrap()).output().unwrap(); println!("{}", String::from_utf8_lossy(&b.stdout).trim());
    print!("before "); io::stdout().flush().unwrap(); sh("echo child").status().unwrap(); println!("after");
    let v: HashMap<String, String> = std::env::vars().filter(|(k, _)| k == "HOME").collect(); println!("{}", v.len());
    println!("{:?} {:?} {}", ExitCode::SUCCESS, ExitCode::from(7), std::process::id() > 1);
    let null = sh("cat; echo x").stdin(Stdio::null()).stdout(Stdio::null()).status().unwrap(); println!("{null}");
    std::env::set_var("ZZ", "q"); println!("{:?} {:?}", std::env::var("ZZ"), std::env::var("NOPE_X"));
    if o.status.success() { ExitCode::SUCCESS } else { ExitCode::from(42) }
}
