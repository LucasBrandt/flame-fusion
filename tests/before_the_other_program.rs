#![allow(deprecated)]
use std::fs::{self, File, FileTimes};
use std::io::{self, Read, Write};
use std::os::darwin::fs::{FileTimesExt, MetadataExt as Darwin};
use std::os::unix::fs::{chown, fchown, lchown, MetadataExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("dropped {}", self.0); } }

fn at(s: i64, n: u32) -> SystemTime {
    if s < 0 { UNIX_EPOCH - Duration::from_secs(-s as u64) + Duration::from_nanos(n as u64) } else { UNIX_EPOCH + Duration::new(s as u64, n) }
}

fn main() {
    let dir = std::env::temp_dir().join(format!("before-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();

    // Something runs in the new process first.
    let mut count = 0;
    let loud = Loud("closure");
    let mut c = Command::new("/bin/sh");
    c.args(["-c", "echo and then; pwd; exit 3"]).current_dir("/").stdout(Stdio::piped());
    unsafe {
        c.pre_exec(move || { let _l = &loud; count += 1; println!("first {count}"); io::stdout().flush()?; println!("{}", std::env::current_dir()?.display()); Ok(()) });
        c.pre_exec(|| { println!("second"); Ok(()) });
    }
    for _ in 0..2 {
        let o = c.spawn().unwrap().wait_with_output().unwrap();
        println!("{} {:?}", o.status, String::from_utf8_lossy(&o.stdout));
    }
    drop(c);
    for e in [io::Error::from_raw_os_error(13), io::Error::other("no number")] {
        let mut e = Some(e);
        let mut c = Command::new("true");
        unsafe { c.pre_exec(move || Err(e.take().unwrap())); }
        println!("{:?}", c.status().map_err(|e| (e.kind(), e.raw_os_error())));
    }
    let mut c = Command::new("/not/there");
    unsafe { c.pre_exec(|| { eprintln!("was here"); Ok(()) }); }
    println!("{:?}", c.status().map_err(|e| e.kind()));
    println!("{:?}", c.exec().kind());
    let mut c = Command::new("true");
    unsafe { c.pre_exec(|| { let _x = Loud("never"); panic!("in {}", "between") }); }
    println!("{:?} {:?}", c.status().map(|s| s.signal()), std::thread::panicking());
    let me = fs::metadata(&dir).unwrap();
    let mut c = Command::new("sh");
    c.arg("-c").arg("cat; echo $0").arg("x").stdin(Stdio::piped()).stdout(Stdio::piped()).uid(MetadataExt::uid(&me)).process_group(0);
    println!("{:?}", c.spawn().map(|mut p| { p.stdin.take().unwrap().write_all(b"in ").unwrap(); let mut s = String::new(); p.stdout.take().unwrap().read_to_string(&mut s).unwrap(); (s, p.wait().unwrap()) }).map_err(|e| e.kind()));

    // Times.
    let p = dir.join("f");
    let f = File::create(&p).unwrap();
    let show = |m: fs::Metadata| println!("{:?} {:?} {:?} {}.{} {}.{}", m.accessed().map(|t| t == at(100, 5)), m.modified().unwrap() == at(200, 7), m.created().unwrap() == at(150, 9), m.st_mtime(), m.st_mtime_nsec(), m.st_birthtime(), Darwin::st_birthtime_nsec(&m));
    let t = FileTimes::new().set_accessed(at(100, 5)).set_modified(at(200, 7)).set_created(at(150, 9));
    println!("{t:?}");
    f.set_times(t).unwrap(); show(f.metadata().unwrap());
    fs::set_times(&p, FileTimes::new().set_modified(at(-7, 999_999_999))).unwrap();
    println!("{:?}", f.metadata().unwrap().st_mtime());
    println!("{:?} {:?}", f.set_times(FileTimes::new()).is_ok(), fs::set_times(&p, FileTimes::new()).is_ok());
    let l = dir.join("l"); std::os::unix::fs::symlink(&p, &l).unwrap();
    fs::set_times_nofollow(&l, t).unwrap();
    show(fs::symlink_metadata(&l).unwrap()); println!("{}", fs::metadata(&l).unwrap().st_mtime());
    fs::set_times(&l, t).unwrap(); show(fs::metadata(&p).unwrap());
    println!("{:?}", fs::set_times(dir.join("none"), t).map_err(|e| e.kind()));
    println!("{}", me.st_uid() == me.uid() && me.st_mode() == me.mode() && me.st_ino() == me.ino());

    // Owners.
    println!("{:?} {:?} {:?}", chown(&p, None, None).is_ok(), lchown(&l, Some(me.uid()), None).is_ok(), fchown(&f, None, Some(f.metadata().unwrap().gid())).is_ok());
    println!("{:?} {:?}", chown(dir.join("none"), None, None).map_err(|e| e.kind()), std::os::unix::fs::chroot("/").map_err(|e| e.kind()));
    fs::remove_dir_all(&dir).unwrap();
    println!("the end"); 
    println!("{:?}", Command::new("/bin/sh").args(["-c", "echo $0; echo lost >&2"]).arg0("other").stdin(Stdio::null()).stderr(Stdio::null()).exec());
}
