// exit: 101
// What a destructor counts while a panic of std's own unwinds.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

static COUNT: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        COUNT.fetch_add(1, SeqCst);
        LIVE.fetch_add(l.size(), SeqCst);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), SeqCst);
        System.dealloc(p, l)
    }
}

#[global_allocator]
static A: Counting = Counting;

struct Tells(&'static str);
impl Drop for Tells {
    fn drop(&mut self) {
        println!("{}: {} made, {} bytes left", self.0, COUNT.load(SeqCst), LIVE.load(SeqCst));
    }
}

#[derive(Debug)]
struct Trouble { code: i32, at: [u8; 3], why: Option<Box<Trouble>> }

fn find(n: i32) -> Result<i32, Trouble> {
    if n > 0 { return Ok(n); }
    Err(Trouble { code: n, at: [1, 2, 3], why: Some(Box::new(Trouble { code: 7, at: [0; 3], why: None })) })
}

fn main() {
    let _whole = Tells("main");
    println!("{}", find(3).unwrap());
    let _inner = Tells("inner");
    let list = vec![1, 2, 3];
    println!("{}", list.iter().map(|n| find(1 - n)).map(|r| r.unwrap()).sum::<i32>());
}
