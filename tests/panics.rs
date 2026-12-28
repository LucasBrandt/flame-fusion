use std::panic::{self, Location};
use std::cell::RefCell;
#[derive(Debug)] struct S { v: Vec<i32> }
impl S { #[track_caller] fn at(&self, i: usize) -> i32 { if i >= self.v.len() { panic!("no {}", i); } self.v[i] } fn plain(&self, i: usize) -> i32 { self.v[i] }
  #[track_caller] fn need(o: Option<i32>) -> i32 { o.expect("needed") } }
#[track_caller] fn whoami() -> &'static Location<'static> { Location::caller() }
#[track_caller] fn deep() -> &'static Location<'static> { whoami() }
fn not_tracked() -> &'static Location<'static> { Location::caller() }
fn div(a: i32, b: i32) -> i32 { a / b }
fn main() {
    panic::set_hook(Box::new(|info| { let l = info.location().unwrap(); println!("hook {}:{} {:?} | {}", l.line(), l.column(), info.payload_as_str(), info.to_string().lines().count()); }));
    println!("{} {}", whoami().line(), whoami().column()); let l = deep(); println!("{}:{} {}", l.line(), l.column(), not_tracked().line()); println!("{}", l.file().ends_with(".rs"));
    let s = S { v: vec![1, 2, 3] };
    let r = RefCell::new(1);
    let t: Vec<Box<dyn Fn() + panic::RefUnwindSafe + panic::UnwindSafe>> = vec![
        Box::new(|| { panic!("plain") }), Box::new(|| { let x: Option<i32> = None; x.unwrap(); }), Box::new(|| { let e: Result<i32, String> = Err("bad".into()); e.unwrap(); }),
        Box::new(|| { "x".parse::<i32>()
            .expect("number"); }),
        Box::new(|| { let v = vec![1]; let i = v.len() + 4; println!("{}", v[i]); }), Box::new(|| { div(1, 0); }), Box::new(|| { let x = i32::MAX; let y = x.abs() + std::hint::black_box(1); println!("{y}"); }),
        Box::new(|| { S { v: vec![] }.at(3); }), Box::new(|| { S { v: vec![] }.plain(0); }), Box::new(|| { S::need(None); }), Box::new(|| assert!(1 + 1 == 3)), Box::new(|| assert_eq!(1, 2, "msg {}", 5)),
        Box::new(|| { let mut n = 250u8; for _ in 0..10 { n += 1; } println!("{n}"); }), Box::new(|| unreachable!()), Box::new(|| { let a = [1, 2]; let i = a.len(); println!("{}", a[i]); }), Box::new(|| { let x = std::hint::black_box(i32::MIN); println!("{}", -x); }), Box::new(|| { let z = String::new().len() as u32; println!("{}", 5 % z); }), Box::new(|| { let z = std::hint::black_box(40u32); println!("{}", 5u8 << z); }), Box::new(|| { let r = RefCell::new(1); let _a = r.borrow_mut(); let _b = r.borrow(); }), Box::new(|| { panic::panic_any(42i32) }),
        Box::new(|| { let v: Vec<i32> = vec![3, 1]; let _ = v.iter().map(|x| 10 / (x - 1)).sum::<i32>(); }),
    ];
    for f in &t { println!("{}", panic::catch_unwind(|| f()).is_err()); }
    println!("{} {}", s.at(1), r.borrow());
    let prev = panic::take_hook(); panic::set_hook(Box::new(move |i| { print!("wrap "); prev(i); })); let e = panic::catch_unwind(|| { panic!("again") }).unwrap_err(); println!("{:?}", e.downcast_ref::<&str>());
    struct D; impl Drop for D { fn drop(&mut self) { println!("dropping, panicking: {}", std::thread::panicking()); } }
    let _ = panic::catch_unwind(|| { let _d = D; panic!("order") }); let h = std::thread::Builder::new().name("w".into()).spawn(|| { panic!("in thread") }).unwrap(); println!("{}", h.join().is_err());
    let _ = panic::take_hook(); let r = panic::catch_unwind(|| panic::resume_unwind(Box::new("quiet"))); println!("{:?}", r.unwrap_err().downcast::<&str>().unwrap());
}
