use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::os::unix::net::UnixStream;
use std::time::Duration;

fn main() {
    // Reading and writing without waiting.
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = l.local_addr().unwrap();
    let mut a = TcpStream::connect(at).unwrap();
    let (mut b, _) = l.accept().unwrap();
    a.set_nonblocking(true).unwrap();
    let mut buf = [0; 4];
    println!("{:?}", a.read(&mut buf).map_err(|e| (e.kind(), e.to_string())));
    println!("{:?}", a.read_to_end(&mut Vec::new()).map_err(|e| e.kind()));
    println!("{:?}", a.peek(&mut buf).map_err(|e| e.kind()));
    let much = vec![7u8; 1 << 16];
    let mut sent = 0;
    let e = loop {
        match a.write(&much) {
            Ok(n) => sent += n,
            Err(e) => break e,
        }
    };
    println!("{:?} {}", e.kind(), sent > 0);
    drop(a);
    let mut got = Vec::new();
    println!("{}", b.read_to_end(&mut got).unwrap() == sent);
    // What a listener that does not wait gives out.
    l.set_nonblocking(true).unwrap();
    println!("{:?}", l.accept().map(|_| ()).map_err(|e| e.kind()));
    let mut c = TcpStream::connect(at).unwrap();
    let mut d = loop {
        match l.accept() {
            Ok((s, _)) => break s,
            Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(1)),
            Err(e) => panic!("{e}"),
        }
    };
    println!("{:?}", d.read(&mut buf).map_err(|e| e.kind()));
    d.set_nonblocking(false).unwrap();
    c.write_all(b"four").unwrap();
    println!("{:?} {buf:?}", d.read(&mut buf));
    drop(c);
    println!("{:?}", d.read(&mut buf));
    d.set_nonblocking(true).unwrap();
    println!("{:?}", d.read(&mut buf));
    // The same through a copy: it is up to the socket, not to who holds it.
    let (x, y) = UnixStream::pair().unwrap();
    let mut z = x.try_clone().unwrap();
    x.set_nonblocking(true).unwrap();
    println!("{:?}", z.read(&mut buf).map_err(|e| e.kind()));
    println!("{:?}", (&x).read(&mut buf).map_err(|e| e.kind()));
    (&y).write_all(b"ab").unwrap();
    println!("{:?}", z.read(&mut buf));
    let u = UdpSocket::bind("127.0.0.1:0").unwrap();
    u.set_nonblocking(true).unwrap();
    println!("{:?}", u.recv_from(&mut buf).map_err(|e| e.kind()));
    println!("{:?}", u.recv(&mut buf).map_err(|e| e.kind()));
    // Any time will do.
    let c = TcpStream::connect_timeout(&at, Duration::MAX).unwrap();
    for t in [Duration::MAX, Duration::from_secs(1 << 40), Duration::from_secs(1 << 31), Duration::from_secs(100_000_000), Duration::from_nanos(1)] {
        println!("{:?} {:?}", c.set_read_timeout(Some(t)).map_err(|e| (e.kind(), e.to_string())), c.read_timeout());
        println!("{:?} {:?}", c.set_write_timeout(Some(t)).map_err(|e| (e.kind(), e.to_string())), c.write_timeout());
    }
}
