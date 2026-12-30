use std::fs::{self, File};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

fn number(x: &dyn AsRawFd) -> bool {
    x.as_raw_fd() > 2
}

fn same<T: AsFd + AsRawFd>(x: &T) -> bool {
    x.as_fd().as_raw_fd() == x.as_raw_fd()
}

fn through<T: IntoRawFd + FromRawFd>(x: T) -> T {
    let fd: RawFd = x.into_raw_fd();
    unsafe { T::from_raw_fd(fd) }
}

fn owned<T: Into<OwnedFd> + From<OwnedFd>>(x: T) -> T {
    let fd: OwnedFd = x.into();
    T::from(fd)
}

trait Handle {
    fn handle(&self) -> &'static str;
}

impl Handle for File {
    fn handle(&self) -> &'static str {
        "mine"
    }
}

impl Handle for TcpStream {
    fn handle(&self) -> &'static str {
        "mine, too"
    }
}

fn main() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = l.local_addr().unwrap();
    let c = TcpStream::connect(at).unwrap();
    let (s, _) = l.accept().unwrap();
    let u = UdpSocket::bind("127.0.0.1:0").unwrap();
    let (x, y) = UnixStream::pair().unwrap();
    let d = UnixDatagram::unbound().unwrap();
    println!("{} {} {} {} {}", number(&l), number(&c), number(&u), number(&x), number(&d));
    println!("{} {} {} {}", same(&l), same(&c), same(&u), same(&x));
    println!("{} {} {}", number(&Rc::new(File::open("/dev/null").unwrap())), number(&Arc::new(UnixStream::pair().unwrap().0)), number(&Box::new(1000)));
    println!("{}", c.handle());

    // Away and back again: it stays the same socket, with what was said of it.
    c.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
    let mut c = through(c);
    println!("{:?} {}", c.read_timeout().unwrap(), c.peer_addr().unwrap() == at);
    println!("{:?}", c.read(&mut [0; 3]).map_err(|e| e.kind()));
    let mut s = owned(s);
    s.write_all(b"hello").unwrap();
    s.set_nonblocking(true).unwrap();
    let mut s = owned(s);
    println!("{:?}", s.read(&mut [0; 3]).map_err(|e| e.kind()));
    let mut b = [0; 5];
    c.read_exact(&mut b).unwrap();
    println!("{:?}", std::str::from_utf8(&b));
    let l = through(l);
    let again = TcpStream::connect(at).unwrap();
    println!("{}", l.accept().unwrap().1 == again.local_addr().unwrap());
    let u = through(u);
    u.send_to(b"abc", u.local_addr().unwrap()).unwrap();
    println!("{:?}", u.recv_from(&mut b).map(|x| x.0));
    let (mut x, mut y) = (through(x), owned(y));
    y.write_all(b"xy").unwrap();
    println!("{:?}", x.read(&mut b));
    let copy: UnixStream = x.as_fd().try_clone_to_owned().unwrap().into();
    drop(x);
    (&copy).write_all(b"still").unwrap();
    drop(copy);
    let mut t = String::new();
    println!("{:?} {t}", y.read_to_string(&mut t));

    let dir = std::env::temp_dir().join(format!("fds-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let l = through(UnixListener::bind(dir.join("s")).unwrap());
    let from = UnixStream::connect(dir.join("s")).unwrap();
    println!("{:?} {:?}", l.accept().is_ok(), l.local_addr().unwrap().as_pathname().map(|p| p.ends_with("s")));
    drop(from);
    let mut f = owned(File::create_new(dir.join("f")).unwrap());
    f.write_all(b"one two three").unwrap();
    let mut f = through(f);
    println!("{} {:?} {:?}", f.handle(), f.set_len(7), f.metadata().map(|m| m.len()));
    println!("{:?}", f.seek(SeekFrom::End(0)));
    drop(f);
    println!("{:?}", fs::read_to_string(dir.join("f")));

    // A program's own streams.
    let (r, w) = std::io::pipe().unwrap();
    let mut child = Command::new("cat").stdin(Stdio::from(OwnedFd::from(r))).stdout(Stdio::piped()).spawn().unwrap();
    let mut w = File::from(OwnedFd::from(w));
    w.write_all(b"to the cat").unwrap();
    drop(w);
    let mut out = File::from(OwnedFd::from(child.stdout.take().unwrap()));
    let mut t = String::new();
    out.read_to_string(&mut t).unwrap();
    println!("{t} {}", child.wait().unwrap());
    let mut child = Command::new("cat").stdin(Stdio::piped()).stdout(File::create(dir.join("g")).unwrap()).spawn().unwrap();
    let raw = child.stdin.take().unwrap().into_raw_fd();
    let mut w = unsafe { File::from_raw_fd(raw) };
    write!(w, "{}", raw > 2).unwrap();
    drop(w);
    println!("{} {:?}", child.wait().unwrap(), fs::read_to_string(dir.join("g")));
    fs::remove_dir_all(&dir).unwrap();

    // Nothing is open here, which nobody notices before it is used.
    let none = unsafe { OwnedFd::from_raw_fd(100_000) };
    println!("{none:?} {:?}", none.try_clone().map_err(|e| e.raw_os_error()));
    let mut none = File::from(none);
    println!("{:?} {:?}", none.read(&mut b).map_err(|e| e.raw_os_error()), none.metadata().map(|_| ()).map_err(|e| e.raw_os_error()));
    println!("{}", none.into_raw_fd());
    let fd = unsafe { BorrowedFd::borrow_raw(1) };
    println!("{fd:?} {} {}", std::io::stdout().lock().as_raw_fd(), std::io::stdin().as_fd().as_raw_fd());
    println!("{:?}", TcpStream::connect(at).map(|_| ErrorKind::Other).map_err(|e| e.kind()));
}
