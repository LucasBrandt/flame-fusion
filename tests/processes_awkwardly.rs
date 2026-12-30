// exit: 7
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::time::{Duration, Instant};

fn sh(s: &str) -> Command { let mut c = Command::new("/bin/sh"); c.arg("-c").arg(s); c }
fn show(o: io::Result<Output>) -> String {
    match o { Ok(o) => format!("{} {:?} {:?}", o.status, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)), Err(e) => format!("{:?} {e}", e.kind()) }
}
fn st(s: io::Result<ExitStatus>) -> String {
    s.map(|s| format!("{s} {:?} {:?} {} {:?} {} {}", s.code(), s.signal(), s.success(), s.stopped_signal(), s.core_dumped(), s.into_raw())).unwrap_or_else(|e| e.to_string())
}
fn main() -> io::Result<()> {
    println!("{}", show(sh("echo out; echo err >&2; exit 300").output()));
    println!("{}", show(sh("cat; echo $?").output()));
    println!("{}", st(sh("kill -9 $$").status()));
    println!("{}", st(sh("kill -TERM $$; sleep 5").status()));
    println!("{}", st(sh("exit 255").status()));
    println!("{}", show(Command::new("").output()));
    println!("{}", show(Command::new("no such program").output()));
    println!("{}", show(Command::new("/").output()));
    println!("{}", show(Command::new("/etc/hosts").output()));
    println!("{}", show(Command::new("a\0b").output()));
    println!("{}", show(sh("true").arg("x\0").output()));
    println!("{}", show(sh("true").env("a\0", "b").output()));
    println!("{}", show(sh("pwd").current_dir("/no/where").output()));
    println!("{}", show(sh("echo $0 $1 $#").args(["a", "b c", ""]).output()));
    println!("{}", show(sh("echo \"$A|$B|$HOME\"").env("A", "1 2").env("B", "").env_remove("HOME").output()));
    println!("{}", show(Command::new("/usr/bin/env").env_clear().env("Z", "1").env("A", "2").output()));
    println!("{}", show(Command::new("/usr/bin/env").env("Z", "1").env_clear().env_remove("Q").output()));
    println!("{}", show(Command::new("sh").arg("-c").arg("echo found").env("PATH", "/bin").output()));
    println!("{}", show(Command::new("sh").arg("-c").arg("echo found").env("PATH", "/nowhere").output()));
    println!("{}", show(Command::new("sh").arg("-c").arg("echo $PATH").env_remove("PATH").output()).starts_with("exit status: 0"));

    // Talking to one.
    let mut c = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    println!("{:?} {:?} {:?}", c.stdin.is_some(), c.stdout.is_some(), c.stderr.is_some());
    println!("{:?} {}", c.try_wait()?, c.id() > 1);
    let mut i = c.stdin.take().unwrap();
    let mut o = BufReader::new(c.stdout.take().unwrap());
    let mut line = String::new();
    for n in 0..3 { writeln!(i, "line {n}")?; o.read_line(&mut line)?; }
    println!("{line:?}");
    drop(i);
    println!("{} {}", o.read_line(&mut line)?, c.wait()?);
    println!("{:?} {:?} {}", c.try_wait()?, c.kill().map_err(|e| e.kind()), c.wait()?);
    let mut c = sh("sleep 20").spawn()?;
    c.kill()?; let t = Instant::now(); println!("{} {}", st(c.wait()), t.elapsed() < Duration::from_secs(10));
    println!("{:?}", c.kill());
    let mut c = sh("exec sleep 0.05").spawn()?;
    let mut n = 0; while c.try_wait()?.is_none() { n += 1; std::thread::sleep(Duration::from_millis(5)); } println!("{}", n > 0);
    // More than a pipe holds, both ways.
    let mut c = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let mut i = c.stdin.take().unwrap();
    let h = std::thread::spawn(move || i.write_all(&vec![b'x'; 300_000]));
    let o = c.wait_with_output()?; println!("{} {:?}", o.stdout.len(), h.join().unwrap());
    println!("{}", show(sh("head -c 200000 /dev/zero >&2; head -c 200000 /dev/zero").output()).len());
    let mut c = sh("exit 0").stdin(Stdio::piped()).spawn()?; c.wait()?;
    let mut c2 = sh("exec 0<&-; sleep 0.05").stdin(Stdio::piped()).spawn()?; std::thread::sleep(Duration::from_millis(30));
    println!("{:?}", c2.stdin.as_mut().unwrap().write_all(&[0; 100_000]).map_err(|e| e.kind())); c2.wait()?;
    // One into the other.
    let mut a: Child = Command::new("printf").arg("b\\na\\n").stdout(Stdio::piped()).spawn()?;
    let b = Command::new("sort").stdin(a.stdout.take().unwrap()).output(); println!("{} {}", show(b), a.wait()?);
    let mut two = sh("echo 1"); two.stdout(Stdio::piped()); println!("{} {}", show(two.output()), show(two.output()));
    println!("{}", show(sh("echo x").stdout(Stdio::null()).output()));
    println!("{}", show(sh("ps -o pgid= -p $$ | tr -d ' '; echo $$").process_group(0).output()).split("\\n").take(2).map(|x| x.chars().filter(|c| c.is_ascii_digit()).collect::<String>()).map(|x| x.len() > 1).all(|x| x));
    let s = ExitStatus::from_raw(0x137f); println!("{s} {:?} {:?} {:?}", s.code(), s.signal(), s.stopped_signal());
    for r in [0, 0x100, 0xff00, 9, 0x8b, 0xffff, 1 << 16, -1] { println!("{r} {}", st(Ok(ExitStatus::from_raw(r)))); }
    println!("{:?} {:?}", ExitStatus::default(), sh("exit 7").output()?);
    let mut rest = String::new(); io::stdin().read_to_string(&mut rest)?; println!("{rest:?}");
    println!("{:?}", io::Error::from(ErrorKind::NotFound));
    std::process::exit(256 + 7)
}
