use std::cell::*; use std::sync::*; use std::rc::Rc;
fn main() {
    let m: Mutex<i32> = 5.into(); println!("{:?}", m);
    let m = Mutex::from(String::from("a")); println!("{:?}", m);
    let m: RwLock<Vec<u8>> = vec![1].into(); println!("{:?}", m);
    let m = RwLock::from('c'); println!("{:?}", m);
    let m: OnceCell<i32> = 5.into(); println!("{:?}", m);
    let m: OnceLock<i32> = OnceLock::from(5); println!("{:?} {:?}", m, m.set(4));
    let m: RefCell<i32> = 5.into(); println!("{:?}", m);
    let m: Cell<_> = Cell::from(5); println!("{:?}", m);
    let m: Rc<Mutex<_>> = Rc::new('x'.into()); println!("{:?}", m);
    let m: Arc<Mutex<Option<i32>>> = Arc::new(Mutex::from(None)); println!("{:?}", m);
    let m: Arc<_> = Arc::from(5u8); println!("{:?}", m);
    more::go();
}
mod more { use std::sync::atomic::*; use std::path::*; use std::ffi::*; use std::collections::*; use std::borrow::Cow; use std::rc::Rc;

pub fn go() {
    let a: AtomicU32 = 5.into(); println!("{:?}", a);
    let a = AtomicBool::from(true); println!("{:?}", a);
    let p: PathBuf = "a/b".into(); println!("{:?}", p);
    let p: OsString = String::from("x").into(); println!("{:?}", p);
    let b: Box<Path> = Path::new("q").into(); println!("{:?}", b);
    let b: Box<str> = "q".into(); let s: String = b.into(); println!("{:?}", s);
    let b: Rc<[_]> = vec![1, 2].into(); println!("{:?}", b);
    let b: Rc<[_]> = [1, 2].into(); println!("{:?}", b);
    let c: Cow<[i32]> = vec![1].into(); println!("{:?}", c.into_owned());
    let c: Cow<str> = 'x'.to_string().into(); let v: Vec<u8> = c.clone().into_owned().into(); println!("{:?}", v);
    let l: LinkedList<_> = [1, 2].into(); println!("{:?}", l);
    let v: Vec<_> = BinaryHeap::from(vec![1]).into(); println!("{:?}", v);
    let a: [u8; 4] = std::net::Ipv4Addr::LOCALHOST.octets().into(); println!("{:?}", a);
    let t: (i32, i32) = [1, 2].into(); let a: [i32; 2] = t.into(); println!("{t:?} {a:?}");
    let n: u32 = 'a'.into(); let c: char = 97u8.into(); let f: f64 = 3i32.into(); let i: i128 = u64::MAX.into(); println!("{n} {c} {f} {i}");
    let e: Box<dyn std::error::Error> = "e".into(); println!("{e:?} {e}");
    let e: Box<dyn std::error::Error + Send + Sync> = format!("f").into(); println!("{e:?} {e}");
    let p: std::task::Poll<i32> = 4.into(); println!("{p:?}");
    let s: String = 'c'.into(); let t: String = Cow::from("cc").into(); println!("{s}{t}");
}}
