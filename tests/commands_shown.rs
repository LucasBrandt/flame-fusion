use std::process::*; use std::os::unix::process::CommandExt;
fn main() {
  let mut c = Command::new("é\"x\n"); println!("{c:?}\n{c:#?}"); c.args(["1", "b c", "ü\u{1}"]); println!("{c:?}\n{c:#?}");
  c.arg0("é\"x\n"); println!("{c:?}"); c.arg0("other"); println!("{c:?}\n{c:#?}");
  c.env("A", "b"); c.env_remove("C"); println!("{c:?}\n{c:#?}"); c.env_clear(); println!("{c:?}\n{c:#?}"); c.env("Z", "y");
  c.current_dir("/a b").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::inherit()).uid(3).gid(4).process_group(5); println!("{c:?}\n{c:#?}");
  let mut d = Command::new("x"); d.env_clear(); println!("{d:#?}"); println!("{:#?}", Some(d));
  let mut e = Command::new("y"); e.stdin(std::fs::File::open("/dev/null").unwrap()); let t = format!("{e:#?}"); println!("{}", t.replace(|c: char| c.is_ascii_digit(), "N"));
}
