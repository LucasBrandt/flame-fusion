use std::io::{self, prelude::*, BufReader, ErrorKind};
use std::net::*;
use std::thread;
use std::time::Duration;
fn handle(s: TcpStream) -> io::Result<usize> {
    let mut w = s.try_clone()?; let r = BufReader::new(s); let mut n = 0;
    for l in r.lines() { let l = l?; if l == "quit" { break; } writeln!(w, "echo {l}")?; n += 1; }
    Ok(n)
}
fn main() -> io::Result<()> {
    let l = TcpListener::bind("127.0.0.1:0")?; let addr = l.local_addr()?; println!("{} {}", addr.ip(), addr.port() > 0);
    let t = thread::spawn(move || { let mut tot = 0; for s in l.incoming().take(2) { tot += handle(s.unwrap()).unwrap(); } tot });
    let mut c = TcpStream::connect(addr)?; c.write_all(b"a\nb\nquit\n")?; let mut s = String::new(); c.read_to_string(&mut s)?; println!("{s:?}");
    { let mut c = TcpStream::connect(("127.0.0.1", addr.port()))?; writeln!(c, "one")?; let mut r = BufReader::new(&c); let mut s = String::new(); r.read_line(&mut s)?; print!("{s}"); println!("{}", c.peer_addr()? == addr); c.shutdown(Shutdown::Write)?; s.clear(); println!("{}", r.read_line(&mut s)?); }
    println!("{}", t.join().unwrap());
    let e = TcpStream::connect(addr).unwrap_err(); println!("{e} {:?}", e.kind());
    let l = TcpListener::bind("127.0.0.1:0")?; l.set_nonblocking(true)?; let e = l.accept().unwrap_err(); println!("{:?} {e}", e.kind() == ErrorKind::WouldBlock);
    let c = TcpStream::connect(l.local_addr()?)?; c.set_read_timeout(Some(Duration::from_millis(20)))?; println!("{:?} {:?}", c.read_timeout()?, (&c).read(&mut [0; 4]).map_err(|e| e.kind()));
    println!("{}", c.set_read_timeout(Some(Duration::ZERO)).unwrap_err()); c.set_nodelay(true)?; println!("{} {:?}", c.nodelay()?, c.take_error()?);
    let e = TcpListener::bind(l.local_addr()?).unwrap_err(); println!("{:?}", e.kind());
    let a = UdpSocket::bind("127.0.0.1:0")?; let b = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    println!("{}", a.send_to(b"hello", b.local_addr()?)?); let mut buf = [0u8; 10]; let (n, from) = b.recv_from(&mut buf)?; println!("{} {:?} {}", n, &buf[..n], from == a.local_addr()?);
    b.connect(from)?; b.send(b"yo")?; println!("{}", a.recv(&mut buf[..1])?); println!("{:?}", &buf[..2]);
    println!("{:?} {:?}", "nonsense".to_socket_addrs().map(|_| ()).unwrap_err().to_string(), TcpStream::connect("1.2.3.4:99999").unwrap_err().to_string());
    println!("{:?}", TcpListener::bind(&[][..] as &[SocketAddr]).unwrap_err().to_string());
    let ip: IpAddr = "::1".parse().unwrap(); println!("{ip} {ip:?} {:?}", SocketAddr::new(ip, 80));
    for s in ["1.2.3.4", "01.2.3.4", "1.2.3", "::", "1::2", "fe80::1:2:3", "::ffff:1.2.3.4", "1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7::", "g::", "1.2.3.4.5", "256.1.1.1", "::1.2.3.4", "1:0:0:2:0:0:0:3"] { match s.parse::<IpAddr>() { Ok(i) => println!("{s} -> {i} {} {}", i.is_loopback(), i.is_ipv4()), Err(e) => println!("{s}: {e}") } }
    for s in ["1.2.3.4:80", "[::1]:80", "[fe80::1%5]:1", "1.2.3.4", "1.2.3.4:", "1.2.3.4:65536", "[::1]", "x:1"] { println!("{s} {:?}", s.parse::<SocketAddr>()); }
    println!("[{:>20}] [{:<20}] [{:^20}]", Ipv4Addr::new(1, 2, 3, 4), "[::1]:80".parse::<SocketAddr>().unwrap(), Ipv6Addr::LOCALHOST);
    let mut sa: SocketAddr = ([10, 0, 0, 1], 8080).into(); sa.set_port(81); let sb = sa; sa.set_ip(IpAddr::V6(Ipv6Addr::UNSPECIFIED)); println!("{sa} {sb} {:?}", sa.cmp(&sb));
    let mut v = vec![Ipv4Addr::new(9, 0, 0, 1), Ipv4Addr::from(0x01020304), Ipv4Addr::LOCALHOST]; v.sort(); println!("{v:?} {}", u32::from(v[0]));
    println!("{:?} {:?}", Ipv4Addr::new(255, 255, 255, 0) & Ipv4Addr::new(192, 168, 7, 9), !Ipv4Addr::LOCALHOST);
    assert_eq!(IpAddr::V4(Ipv4Addr::LOCALHOST), Ipv4Addr::LOCALHOST); println!("{}", IpAddr::V4(Ipv4Addr::LOCALHOST) == Ipv4Addr::LOCALHOST);
    Ok(())
}
