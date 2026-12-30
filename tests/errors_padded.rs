use std::{cell::RefCell, io, net::*, sync::*, time::*, ffi::*, fmt::Display, alloc::Layout, collections::TryReserveError};
fn p<T: Display>(n: &str, x: T) { println!("{n}: [{x:>60}] [{x:.4}] [{x:<+#5}]"); }

fn main() {
    p("int", "x".parse::<i32>().unwrap_err()); p("float", "x".parse::<f32>().unwrap_err()); p("bool", "x".parse::<bool>().unwrap_err()); p("char", "xy".parse::<char>().unwrap_err()); p("tryint", u8::try_from(-1).unwrap_err()); p("trychar", char::try_from(0xD800u32).unwrap_err());
    p("utf8", std::str::from_utf8(&[255]).unwrap_err()); p("fromutf8", String::from_utf8(vec![255]).unwrap_err()); p("utf16", String::from_utf16(&[0xD800]).unwrap_err()); p("dec16", char::decode_utf16([0xD800u16]).next().unwrap().unwrap_err());
    p("addr", "x".parse::<IpAddr>().unwrap_err()); p("sock", "x".parse::<SocketAddr>().unwrap_err());
    let c = RefCell::new(1); let g = c.borrow_mut(); p("borrow", c.try_borrow().unwrap_err()); p("borrowmut", c.try_borrow_mut().unwrap_err()); drop(g);
    let (tx, rx) = mpsc::channel::<i32>(); p("tryrecv", rx.try_recv().unwrap_err()); drop(tx); p("recv", rx.recv().unwrap_err()); p("tryrecv2", rx.try_recv().unwrap_err()); p("timeout", rx.recv_timeout(Duration::from_millis(1)).unwrap_err());
    let (tx, rx) = mpsc::channel::<i32>(); drop(rx); p("send", tx.send(1).unwrap_err()); let m = Mutex::new(1); let g = m.lock().unwrap(); p("trylock", m.try_lock().unwrap_err()); drop(g);
    p("nul", CString::new("a\0b").unwrap_err()); p("withnul", CStr::from_bytes_with_nul(b"ab").unwrap_err()); p("until", CStr::from_bytes_until_nul(b"ab").unwrap_err());
    p("io1", io::Error::new(io::ErrorKind::Other, "custom")); p("io2", io::Error::from(io::ErrorKind::NotFound)); p("io3", io::Error::from_raw_os_error(2)); p("kind", io::ErrorKind::NotFound); p("var", std::env::var("NOPE_X").unwrap_err());
    p("layout", Layout::from_size_align(1, 3).unwrap_err()); p("time", SystemTime::UNIX_EPOCH.duration_since(SystemTime::now()).unwrap_err().to_string().len()); p("durf", Duration::try_from_secs_f32(-1.0).unwrap_err()); p("slice", <[i32; 2]>::try_from(&[1][..]).unwrap_err());
    p("ip4", Ipv4Addr::LOCALHOST); p("ip6", Ipv6Addr::LOCALHOST); p("sock4", "1.2.3.4:5".parse::<SocketAddr>().unwrap()); p("sock6", "[::1]:5".parse::<SocketAddr>().unwrap()); p("path", std::path::Path::new("a/b").display()); p("fmt", std::fmt::Error); p("args", format_args!("{}", 5)); p("rc", std::rc::Rc::new("rc")); p("cow", std::borrow::Cow::Borrowed("cow")); p("box", Box::new(5)); p("refcell", c.borrow()); p("nz", std::num::NonZeroI8::new(-3).unwrap()); p("wrap", std::num::Wrapping(3)); p("panic", std::panic::catch_unwind(|| { std::panic::set_hook(Box::new(|i| { println!("{:>20}|", i.location().unwrap()); })); panic!("x") }).is_err());
}
