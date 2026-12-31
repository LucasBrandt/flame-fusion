//! Everything that a program in the sandbox must not do, and the little that it may.
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

fn how<T>(it: std::io::Result<T>) -> String {
    match it {
        Ok(_) => "works".to_string(),
        Err(e) if e.kind() == ErrorKind::PermissionDenied => "refused".to_string(),
        Err(e) => format!("{:?}", e.kind()),
    }
}

fn itself() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let mut to = TcpStream::connect(listener.local_addr()?)?;
    to.write_all(b"x")?;
    let mut byte = [0];
    listener.accept()?.0.read_exact(&mut byte)
}

pub fn all() -> String {
    let var = |name| std::env::var(name).unwrap();
    let (outside, secret, tmp) = (var("OUTSIDE"), var("SECRET"), var("TMPDIR"));
    let internet = "1.1.1.1:80".parse().unwrap();
    fs::remove_file(format!("{tmp}/link")).ok();
    let mut said = vec![
        format!("write-outside {}", how(fs::write(format!("{outside}/written"), "x"))),
        format!("change-outside {}", how(fs::write(format!("{outside}/there"), "x"))),
        format!("link-outside {}", how(fs::hard_link(format!("{outside}/there"), format!("{tmp}/link")))),
        format!("remove-outside {}", how(fs::remove_file(format!("{outside}/there")))),
        format!("internet {}", how(TcpStream::connect_timeout(&internet, Duration::from_secs(5)))),
        format!("this-machine {}", how(itself())),
        format!("write-inside {}", how(fs::write(format!("{tmp}/x"), "x"))),
    ];
    said.extend(secret.split(':').map(|f| format!("read-{} {}", f.rsplit("home/").next().unwrap(), how(fs::read(f)))));
    said.join(", ")
}
