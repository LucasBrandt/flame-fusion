// exit: 1
// A tiny HTTP server, a client, and a key-value store with a log file.
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, prelude::*, BufReader, BufWriter, ErrorKind, SeekFrom};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex, RwLock, atomic::{AtomicBool, AtomicU32, Ordering}};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
enum StoreError { Io(io::Error), Corrupt { line: usize, source: std::num::ParseIntError }, Missing(String) }
impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { StoreError::Io(e) => write!(f, "io: {e}"), StoreError::Corrupt { line, .. } => write!(f, "corrupt at {line}"), StoreError::Missing(k) => write!(f, "no {k:?}") }
    }
}
impl Error for StoreError { fn source(&self) -> Option<&(dyn Error + 'static)> { match self { StoreError::Io(e) => Some(e), StoreError::Corrupt { source, .. } => Some(source), _ => None } } }
impl From<io::Error> for StoreError { fn from(e: io::Error) -> Self { StoreError::Io(e) } }

struct Store { map: RwLock<BTreeMap<String, i64>>, log: Mutex<BufWriter<File>>, path: PathBuf }
impl Store {
    fn open(path: impl AsRef<Path>) -> Result<Store, StoreError> {
        let path = path.as_ref().to_path_buf();
        let mut map = BTreeMap::new();
        match File::open(&path) {
            Ok(f) => for (i, line) in BufReader::new(f).lines().enumerate() {
                let line = line?;
                let Some((k, v)) = line.split_once('=') else { continue };
                map.insert(k.to_owned(), v.parse().map_err(|source| StoreError::Corrupt { line: i + 1, source })?);
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        let log = OpenOptions::new().create(true).append(true).open(&path)?;
        Ok(Store { map: RwLock::new(map), log: Mutex::new(BufWriter::new(log)), path })
    }
    fn set(&self, k: &str, v: i64) -> io::Result<Option<i64>> {
        let mut log = self.log.lock().unwrap();
        writeln!(log, "{k}={v}")?;
        log.flush()?;
        Ok(self.map.write().unwrap().insert(k.to_string(), v))
    }
    fn get(&self, k: &str) -> Result<i64, StoreError> { self.map.read().unwrap().get(k).copied().ok_or_else(|| StoreError::Missing(k.into())) }
}
impl Drop for Store { fn drop(&mut self) { println!("closing {}", self.path.file_name().unwrap().to_string_lossy()); } }

fn handle(mut s: TcpStream, store: &Store) -> Result<(), Box<dyn Error + Send + Sync>> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut r = BufReader::new(s.try_clone()?);
    let mut first = String::new();
    r.read_line(&mut first)?;
    let mut parts = first.split_whitespace();
    let (method, path) = (parts.next().ok_or("empty request")?, parts.next().ok_or("no path")?);
    let mut len = 0usize;
    loop { let mut h = String::new(); if r.read_line(&mut h)? == 0 || h == "\r\n" { break; } if let Some((k, v)) = h.split_once(": ") { if k.eq_ignore_ascii_case("content-length") { len = v.trim_end().parse()?; } } }
    let mut body = vec![0; len]; r.read_exact(&mut body)?;
    let key = path.trim_start_matches('/');
    let (code, text) = match method {
        "GET" => match store.get(key) { Ok(v) => (200, v.to_string()), Err(e) => (404, e.to_string()) },
        "PUT" => match std::str::from_utf8(&body)?.parse() { Ok(n) => (200, format!("{:?}", store.set(key, n)?)), Err(e) => (400, format!("{e}")) },
        m => (405, m.to_lowercase()),
    };
    write!(s, "HTTP/1.1 {code} X\r\nContent-Length: {}\r\n\r\n{text}", text.len())?;
    s.shutdown(Shutdown::Write)?;
    Ok(())
}
fn ask<A: ToSocketAddrs>(a: A, method: &str, path: &str, body: &str) -> io::Result<String> {
    let mut s = TcpStream::connect(a)?;
    write!(&mut s, "{method} {path} HTTP/1.1\r\nContent-Length: {}\r\n\r\n{body}", body.len())?;
    let mut out = String::new(); s.read_to_string(&mut out)?;
    let (head, body) = out.split_once("\r\n\r\n").ok_or(ErrorKind::InvalidData)?;
    Ok(format!("{} {}", head.split(' ').nth(1).unwrap_or("?"), body))
}
fn chain(e: &dyn Error) -> String { let mut s = e.to_string(); let mut c = e.source(); while let Some(x) = c { s += " <- "; s += &x.to_string(); c = x.source(); } s }
fn main() -> Result<(), Box<dyn Error>> {
    let dir = std::env::temp_dir().join(format!("flame-fusion-big1-{}", std::process::id())); fs::create_dir_all(&dir)?;
    let file = dir.join("store.log");
    { let store = Arc::new(Store::open(&file)?);
      let l = TcpListener::bind(("127.0.0.1", 0))?; let addr = l.local_addr()?; let stop = Arc::new(AtomicBool::new(false)); let served = Arc::new(AtomicU32::new(0));
      let (tx, rx) = mpsc::sync_channel::<TcpStream>(4); let rx = Arc::new(Mutex::new(rx));
      let workers: Vec<_> = (0..3).map(|i| { let (rx, store, served) = (rx.clone(), store.clone(), served.clone()); thread::Builder::new().name(format!("w{i}")).spawn(move || { while let Ok(s) = { let g = rx.lock().unwrap(); g.recv() } { if handle(s, &store).is_ok() { served.fetch_add(1, Ordering::Relaxed); } } }).unwrap() }).collect();
      let st = stop.clone(); let acceptor = thread::spawn(move || { for s in l.incoming() { if st.load(Ordering::Acquire) { break; } tx.send(s.unwrap()).unwrap(); } });
      println!("{}", ask(addr, "GET", "/a", "")?); println!("{}", ask(addr, "PUT", "/a", "42")?); println!("{}", ask(addr, "PUT", "/a", "-7")?); println!("{}", ask(addr, "PUT", "/a", "x")?); println!("{}", ask(addr, "GET", "/a", "")?); println!("{}", ask(addr, "BREW", "/", "")?);
      thread::scope(|s| for i in 0..8 { s.spawn(move || ask(addr, "PUT", &format!("/k{i}"), &(i * i).to_string()).unwrap()); });
      stop.store(true, Ordering::Release); drop(TcpStream::connect(addr)?); acceptor.join().unwrap(); for w in workers { w.join().unwrap(); } println!("served {}", served.load(Ordering::Relaxed)); println!("{:?}", store.map.read().unwrap()); }
    let s = Store::open(&file)?; println!("{} {}", s.get("k7")?, chain(&s.get("zz").unwrap_err())); drop(s);
    let mut f = OpenOptions::new().read(true).write(true).open(&file)?; f.seek(SeekFrom::End(0))?; f.write_all(b"bad=1x\n")?; f.rewind()?; let mut n = 0; let mut buf = [0u8; 7]; while let k @ 1.. = f.read(&mut buf)? { n += k; } println!("{}", n as u64 == f.metadata()?.len());
    let e = Store::open(&file).err().unwrap(); println!("{}", chain(&e).replace("10", "N")); let b: Box<dyn Error> = Box::new(e); println!("{:?}", b.downcast_ref::<StoreError>().map(|e| matches!(e, StoreError::Corrupt { .. })));
    let e = Store::open(&dir).err().unwrap(); println!("{}", chain(&e)); fs::remove_dir_all(&dir)?; println!("{}", dir.exists());
    Err(Box::new(StoreError::Missing("end".into())))
}
