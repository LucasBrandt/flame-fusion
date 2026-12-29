// How much is read and written at a time, what is left after an error, and what a Display that gives up does.
use std::io::{self, *};
use std::fmt;
use std::collections::VecDeque;
struct W(Vec<usize>, usize);
impl Write for W { fn write(&mut self, b: &[u8]) -> io::Result<usize> { let n = b.len().min(self.1); self.0.push(b.len()); Ok(n) } fn flush(&mut self) -> io::Result<()> { self.0.push(0); Ok(()) } }
struct R(Vec<usize>, usize);
impl Read for R { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { self.0.push(b.len()); let n = b.len().min(self.1).min(5000); b[..n].fill(b'x'); self.1 -= n; Ok(n) } }
struct Bad;
impl fmt::Display for Bad { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("ab")?; Err(fmt::Error) } }
fn catch<T>(what: &str, f: impl FnOnce() -> T) where T: fmt::Debug { let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); match r { Ok(x) => println!("{what}: ok {x:?}"), Err(e) => println!("{what}: panic {:?}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string()))) } }
fn main() {
    std::panic::set_hook(Box::new(|i| println!("hook {}", i.payload_as_str().unwrap())));
    // copy
    let data = vec![b'a'; 20000];
    let mut w = W(vec![], 1 << 30);
    println!("{:?}", io::copy(&mut &data[..], &mut w)); println!("{:?}", w.0);
    let mut w = W(vec![], 1 << 30);
    println!("{:?}", io::copy(&mut Cursor::new(data.clone()), &mut w)); println!("{:?}", w.0);
    let mut w = W(vec![], 1 << 30);
    println!("{:?}", io::copy(&mut BufReader::new(&data[..]), &mut w)); println!("{:?}", w.0);
    let mut w = W(vec![], 1 << 30);
    println!("{:?}", io::copy(&mut BufReader::with_capacity(100000, &data[..]), &mut w)); println!("{:?}", w.0);
    let mut w = W(vec![], 1 << 30);
    println!("{:?}", io::copy(&mut VecDeque::from(data.clone()), &mut w)); println!("{:?}", w.0);
    let mut r = R(vec![], 20000);
    let mut v = Vec::new();
    println!("{:?}", io::copy(&mut r, &mut v)); println!("{:?}", r.0);
    let mut r = R(vec![], 20000);
    let mut bw = BufWriter::new(W(vec![], 1 << 30));
    println!("{:?}", io::copy(&mut r, &mut bw)); println!("{:?} {:?}", r.0, bw.get_ref().0);
    drop(bw);
    let mut r = R(vec![], 20000);
    let mut w = W(vec![], 1 << 30);
    println!("{:?}", io::copy(&mut r, &mut w)); println!("{:?} {:?}", r.0, w.0);
    let mut r = R(vec![], 20000);
    println!("{:?}", io::copy(&mut (&mut r).take(7000), &mut io::sink())); println!("{:?}", r.0);
    // vecdeque ring
    let mut d: VecDeque<u8> = VecDeque::with_capacity(8);
    d.extend([1, 2, 3, 4, 5, 6]); d.drain(..5); d.extend([7, 8, 9, 10, 11]);
    let mut b = [0; 8];
    println!("{:?} {:?} {:?}", d.read_exact(&mut b[..4]), b, d);
    println!("{:?} {:?}", d.read_exact(&mut b), d.len());
    // invalid utf8
    let mut s = String::from("pre");
    let mut c = Cursor::new(vec![b'o', b'k', 0xff]);
    println!("{:?} {:?} {}", c.read_to_string(&mut s), s, c.position());
    let mut sl: &[u8] = &[b'o', 0xff];
    println!("{:?} {:?} {:?}", sl.read_to_string(&mut s), s, sl);
    let mut dq = VecDeque::from(vec![b'o', 0xff]);
    println!("{:?} {:?} {:?}", dq.read_to_string(&mut s), s, dq);
    let mut br = BufReader::new(&[b'o', 0xff][..]);
    println!("{:?} {:?} {:?}", br.read_to_string(&mut s), s, br);
    let mut br = BufReader::new(&[b'o', 0xff, b'\n', b'z'][..]);
    println!("{:?} {:?} {:?}", br.read_line(&mut s), s, br.buffer());
    // empties
    println!("{:?} {:?} {:?}", io::empty(), io::sink(), io::repeat(3));
    let mut c = Cursor::new(vec![1u8]); c.set_position(5);
    println!("{:?} {:?}", c.write(&[]), c); println!("{:?} {:?}", c.write_all(&[]), c); println!("{:?} {:?}", c.write_vectored(&[]), c);
    println!("{:?}", c.seek(SeekFrom::End(-9)));
    let mut c = Cursor::new([1u8, 2]); c.set_position(5); println!("{:?} {:?} {:?}", c.write(&[4]), c.write_all(&[7]), c);
    println!("{:?}", c.read_exact(&mut [0; 2])); println!("{:?}", c);
    // bad display
    catch("vec", || { let mut v = Vec::new(); write!(v, "x{}y", Bad) });
    catch("slice", || { let mut v = [0u8; 9]; write!(&mut v[..], "x{}y", Bad) });
    catch("slice short", || { let mut v = [0u8; 2]; (write!(&mut v[..], "x{}y", Bad), v) });
    catch("cursor", || { let mut v = Cursor::new(Vec::new()); write!(v, "x{}y", Bad) });
    catch("w", || { let mut v = W(vec![], 100); write!(v, "x{}y", Bad) });
    catch("bufw", || { let mut v = BufWriter::new(W(vec![], 100)); write!(v, "x{}y", Bad) });
    catch("linew", || { let mut v = LineWriter::new(W(vec![], 100)); write!(v, "x{}y", Bad) });
    catch("stdout", || { write!(io::stdout(), "x{}y\n", Bad) });
    catch("println", || { println!("x{}y", Bad) });
    catch("stderr", || { write!(io::stderr(), "x{}y\n", Bad) });
    catch("eprintln", || { eprintln!("x{}y", Bad) });
    catch("format", || { format!("x{}y", Bad) });
    catch("dequeue", || { let mut v = VecDeque::new(); write!(v, "x{}y", Bad) });
    catch("sink", || { write!(io::sink(), "x{}y", Bad) });
    catch("empty", || { write!(io::empty(), "x{}y", Bad) });
}
