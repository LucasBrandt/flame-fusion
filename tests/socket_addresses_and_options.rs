use std::net::{TcpListener, UdpSocket, Ipv4Addr}; use std::os::unix::net::*; use std::io::{Read, Write}; use std::panic::PanicInfo;
fn hook(i: &PanicInfo<'_>) { println!("{:?}", i.location().map(|l| l.line())); }
fn main() {
  let l = TcpListener::bind("[::1]:0").unwrap(); #[allow(deprecated)] { println!("{:?}", l.only_v6()); println!("{:?}", l.set_only_v6(true).map_err(|e| e.kind())); }
  let u = UdpSocket::bind("0.0.0.0:0").unwrap();
  println!("{:?} {:?}", u.multicast_loop_v4(), u.multicast_ttl_v4());
  u.set_multicast_loop_v4(false).unwrap(); u.set_multicast_ttl_v4(7).unwrap(); println!("{:?} {:?}", u.multicast_loop_v4(), u.multicast_ttl_v4());
  println!("{:?}", u.multicast_loop_v6().map_err(|e| e.kind()));
  let g = Ipv4Addr::new(224, 0, 0, 251); println!("{:?} {:?}", u.join_multicast_v4(&g, &Ipv4Addr::LOCALHOST), u.leave_multicast_v4(&g, &Ipv4Addr::LOCALHOST));
  println!("{:?} {:?}", u.leave_multicast_v4(&g, &Ipv4Addr::LOCALHOST).map_err(|e| e.raw_os_error()), u.join_multicast_v4(&Ipv4Addr::LOCALHOST, &Ipv4Addr::UNSPECIFIED).map_err(|e| e.raw_os_error()));
  let v = UdpSocket::bind("[::1]:0").unwrap(); println!("{:?} {:?} {:?}", v.multicast_loop_v6(), v.set_multicast_loop_v6(false), v.multicast_loop_v6());
  println!("{:?}", v.join_multicast_v6(&"ff02::fb".parse().unwrap(), 1).map_err(|e| e.raw_os_error()));
  let dir = std::env::temp_dir().join(format!("ad{}", std::process::id())); std::fs::create_dir(&dir).unwrap();
  let a = SocketAddr::from_pathname(dir.join("s")).unwrap(); println!("{:?} {:?}", a.is_unnamed(), a.as_pathname() == Some(&*dir.join("s")));
  println!("{:?} {:?}", SocketAddr::from_pathname("a\0b").map_err(|e| (e.kind(), e.to_string())), SocketAddr::from_pathname("x".repeat(104)).map_err(|e| (e.kind(), e.to_string())));
  println!("{:?}", UnixStream::connect("a\0b").map(|_| ()).map_err(|e| (e.kind(), e.to_string())));
  let e = SocketAddr::from_pathname("").unwrap(); println!("{e:?} {} {:?}", e.is_unnamed(), e.as_pathname());
  let l = UnixListener::bind_addr(&a).unwrap(); let mut c = UnixStream::connect_addr(&a).unwrap(); let (mut s, _) = l.accept().unwrap(); c.write_all(b"hey").unwrap(); drop(c); let mut t = String::new(); s.read_to_string(&mut t).unwrap(); println!("{t}");
  let b = SocketAddr::from_pathname(dir.join("d")).unwrap(); let d = UnixDatagram::bind_addr(&b).unwrap(); let x = UnixDatagram::unbound().unwrap(); println!("{:?}", x.send_to_addr(b"abcd", &b)); x.connect_addr(&b).unwrap(); println!("{:?}", x.send(b"xyz"));
  let mut m = [0; 8]; println!("{:?} {:?}", d.recv(&mut m), d.recv(&mut m)); println!("{:?}", m);
  println!("{:?}", UnixStream::connect_addr(&e).map(|_| ()).map_err(|e| e.raw_os_error()));
  println!("{:?}", UnixListener::bind_addr(&e).map(|_| ()).map_err(|e| e.raw_os_error()));
  println!("{:?}", UnixDatagram::bind_addr(&e).map(|_| ()).map_err(|e| e.raw_os_error()));
  println!("{:?} {:?}", x.connect_addr(&e).map_err(|e| e.raw_os_error()), x.send_to_addr(b"a", &e).map_err(|e| e.raw_os_error()));
  println!("{:?} {:?}", UnixStream::connect("").map(|_| ()).map_err(|e| e.raw_os_error()), UnixListener::bind("").map(|_| ()).map_err(|e| e.raw_os_error()));
  println!("{:?} {:?} {:?}", UnixDatagram::bind("").map(|_| ()).map_err(|e| e.raw_os_error()), x.connect("").map_err(|e| e.raw_os_error()), x.send_to(b"a", "").map_err(|e| e.raw_os_error()));
  println!("{:?}", UnixDatagram::unbound().unwrap().send_to(b"a", "").map_err(|e| e.raw_os_error()));
  std::fs::remove_dir_all(&dir).unwrap();
  #[allow(deprecated)] std::thread::park_timeout_ms(1);
  std::panic::set_hook(Box::new(hook)); let _ = std::panic::catch_unwind(|| panic!("x"));
}
