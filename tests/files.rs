// exit: 1
use std::fs::{self, File, OpenOptions};
use std::io::{self, prelude::*, BufReader, BufWriter, SeekFrom, ErrorKind};
use std::path::{Path, PathBuf};
struct Tmp(PathBuf);
impl Tmp { fn new(n: &str) -> Tmp { let p = std::env::temp_dir().join(format!("vern-{}-{}", n, std::process::id())); let _ = fs::remove_dir_all(&p); fs::create_dir_all(&p).unwrap(); Tmp(p) } }
impl Drop for Tmp { fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); println!("gone {}", self.0.exists()); } }
fn count<R: Read>(mut r: R) -> io::Result<usize> { let mut b = [0u8; 7]; let mut n = 0; loop { let k = r.read(&mut b)?; if k == 0 { return Ok(n) } n += k; } }
fn save(p: impl AsRef<Path>, lines: &[&str]) -> io::Result<()> { let mut w = BufWriter::new(File::create(p)?); for l in lines { writeln!(w, "{l}")?; } w.flush() }
fn walk(d: &Path, depth: usize, out: &mut Vec<String>) -> io::Result<()> {
    let mut es: Vec<_> = fs::read_dir(d)?.collect::<Result<Vec<_>, _>>()?;
    es.sort_by_key(|e| e.file_name());
    for e in es { let t = e.file_type()?; out.push(format!("{}{:?} {}", " ".repeat(depth), e.file_name(), t.is_dir())); if t.is_dir() { walk(&e.path(), depth + 1, out)?; } }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let t = Tmp::new("a"); let d = &t.0;
    let f = d.join("x.txt");
    save(&f, &["one", "two", "three"])?;
    println!("{:?}", fs::read_to_string(&f)?);
    println!("{}", count(File::open(&f)?)?);
    let mut h = File::open(&f)?; println!("{}", count(&mut h)?); h.seek(SeekFrom::Start(4))?; println!("{}", count(&h)?);
    for (i, l) in BufReader::new(File::open(&f)?).lines().enumerate() { println!("{i} {}", l?); }
    let mut o = OpenOptions::new().append(true).read(true).open(&f)?; write!(o, "4{}", 'x')?; o.rewind()?;
    let mut s = String::new(); o.read_to_string(&mut s)?; println!("{s:?} {}", o.metadata()?.len());
    let mut rw = OpenOptions::new().write(true).read(true).create(true).truncate(true).open(d.join("rw"))?;
    rw.write_all(b"0123456789")?; rw.seek(SeekFrom::Current(-3))?; rw.write_all(b"xy")?; rw.seek(SeekFrom::End(-5))?; let mut b = [0; 3]; rw.read_exact(&mut b)?; println!("{:?} {}", b, rw.stream_position()?);
    println!("{:?}", rw.read_exact(&mut [0; 30]).map_err(|e| (e.kind(), e.to_string())));
    rw.set_len(4)?; println!("{:?}", fs::read(d.join("rw"))?);
    for e in [File::open(d.join("nope")).unwrap_err(), File::create_new(&f).unwrap_err(), fs::create_dir(d).unwrap_err(), fs::remove_dir(d).unwrap_err(), fs::read_dir(&f).unwrap_err(), fs::read_to_string(d).unwrap_err(), OpenOptions::new().open(&f).unwrap_err(), OpenOptions::new().read(true).truncate(true).open(&f).unwrap_err(), File::open("a\0b").unwrap_err(), fs::copy(d, &f).unwrap_err(), fs::metadata(f.join("z")).unwrap_err(), fs::rename(d.join("q"), &f).unwrap_err()] {
        println!("{e} | {e:?} | {:?} {:?}", e.kind(), e.raw_os_error());
    }
    match File::open("/nonexistent") { Ok(_) => {}, Err(e) if e.kind() == ErrorKind::NotFound => println!("nf"), Err(e) => return Err(e.into()) }
    fs::create_dir_all(d.join("a/b/c"))?; fs::write(d.join("a/b/f"), "hé")?; fs::copy(d.join("a/b/f"), d.join("a/g"))?; fs::rename(d.join("a/g"), d.join("a/h"))?;
    let mut out = vec![]; walk(d, 0, &mut out)?; println!("{}", out.join("\n"));
    let m = fs::metadata(&f)?; println!("{} {} {} {:?}", m.is_file(), m.is_dir(), m.permissions().readonly(), m.file_type());
    let mut p = m.permissions(); p.set_readonly(true); fs::set_permissions(&f, p.clone())?; println!("{} {}", fs::metadata(&f)?.permissions().readonly(), File::create(&f).is_err());
    println!("{}", m.modified()?.elapsed()?.as_secs() < 60);
    println!("{} {} {}", f.is_file(), d.is_dir(), d.join("zz").try_exists()?);
    fs::write(d.join("bad"), [0xff, 0xfe])?; let e = fs::read_to_string(d.join("bad")).unwrap_err(); println!("{e} {e:?}");
    println!("{:?}", File::open(d.join("bad"))?.read_to_string(&mut String::new()).unwrap_err().to_string());
    println!("{:?}", fs::canonicalize(d.join("a/../a/b"))? == fs::canonicalize(d.join("a/b"))?);
    let v: Vec<Box<dyn Read>> = vec![Box::new(File::open(&f)?), Box::new(&b"abc"[..]), Box::new(io::empty())]; for r in v { println!("{}", count(r)?); }
    let r: Result<u32, Box<dyn std::error::Error>> = (|| { let s = fs::read_to_string(d.join("missing"))?; Ok(s.trim().parse::<u32>()?) })(); println!("{:?} {}", r, r.as_ref().unwrap_err());
    let e: io::Error = "12x".parse::<i32>().map_err(|e| io::Error::new(ErrorKind::InvalidData, e)).unwrap_err(); println!("{e:?} {e}");
    drop(File::open(&f)?);
    Err(io::Error::new(ErrorKind::Other, "final"))?
}
