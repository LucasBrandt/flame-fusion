use std::os::unix::fs::{PermissionsExt, MetadataExt, OpenOptionsExt, symlink, FileExt};
use std::os::unix::process::ExitStatusExt;
use std::os::unix::ffi::OsStrExt;
use std::os::fd::AsRawFd;
use std::fs; use std::ffi::OsStr; use std::process::Command; use std::path::Path;
fn main() -> std::io::Result<()> {
    let d = std::env::temp_dir().join(format!("vern-os-{}", std::process::id())); fs::create_dir(&d)?;
    let f = d.join("f"); fs::write(&f, "hello world")?;
    fs::set_permissions(&f, fs::Permissions::from_mode(0o640))?;
    let m = fs::metadata(&f)?; println!("{:o} {:o} {} {} {:?}", m.mode(), m.permissions().mode(), m.size(), m.nlink(), m.permissions());
    symlink("f", d.join("l"))?; println!("{:?} {} {}", fs::read_link(d.join("l"))?, d.join("l").is_symlink(), fs::symlink_metadata(d.join("l"))?.file_type().is_symlink());
    let h = fs::File::open(&f)?; let mut b = [0u8; 5]; h.read_exact_at(&mut b, 6)?; println!("{:?} {}", std::str::from_utf8(&b).unwrap(), h.as_raw_fd() > 2);
    let x = fs::OpenOptions::new().write(true).create(true).mode(0o600).open(d.join("m"))?; println!("{:o}", x.metadata()?.mode() & 0o777);
    let s = Command::new("sh").arg("-c").arg("kill -9 $$").status()?; println!("{:?} {:?} {s}", s.signal(), s.code());
    let bad = OsStr::from_bytes(b"a\xffb.t\xc3\xa9"); println!("{:?} {} {:?} {:?}", bad, bad.to_string_lossy(), bad.to_str(), Path::new(bad).extension());
    println!("{:?}", bad.as_bytes()); println!("{} {:?}", Path::new(bad).display(), Path::new(bad));
    fs::remove_dir_all(&d)
}
