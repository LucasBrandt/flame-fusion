// Enums written byte by byte or through other types; Durations and paths in memory.

mod part_w {
use std::mem;
#[repr(u8)] #[derive(Debug, Clone, Copy, PartialEq)] enum E { A(u8), B(u16) = 5, C { x: u8, y: u32 }, D }
#[repr(C)] #[derive(Clone, Copy)] struct Head { tag: u8, a: u8, b: u16, c: u32 }
impl Head { fn sum(&self) -> u32 { self.tag as u32 + self.a as u32 + self.b as u32 + self.c } fn set(&mut self, n: u16) { self.b = n; } }
pub fn main() {
    let mut e = E::A(3); let p = &mut e as *mut E as *mut u8;
    unsafe { println!("{} {}", *p, *p.add(1)); *p.add(1) = 9; println!("{:?}", *(p as *const E)); *p = 5; *(p.add(2) as *mut u16) = 700; println!("{:?}", *(p as *const E)); }
    println!("{e:?}");
    unsafe { *(p.add(2) as *mut u16) = 1000; *p = 0; *p = 5; } println!("{e:?}");
    let h: &mut Head = unsafe { mem::transmute(&mut e) }; h.tag = 6; h.a = 4; h.c = 77; println!("{} {}", h.tag, h.a); let k = *h; println!("{}", k.c); println!("{e:?}");
    e = E::D; let q = &raw mut e as *mut Head; unsafe { (*q).tag = 0; (*q).a = 1; println!("{:?} {}", e, (*q).a); }
    let mut o = Some(5u32); let r = &mut o as *mut Option<u32> as *mut u32; unsafe { *r = 0; } println!("{o:?}"); unsafe { *r = 1; *r.add(1) = 8; } println!("{o:?}");
    let mut b = [E::A(1), E::D]; let s = b.as_mut_ptr() as *mut u8; unsafe { *s.add(mem::size_of::<E>()) = 0; *s.add(mem::size_of::<E>() + 1) = 42; } println!("{b:?}");
    let mut t = true; unsafe { *(&mut t as *mut bool as *mut u8) = 0; } println!("{t}");
}
}

mod part_y {
use std::time::Duration;
pub fn main() {
    let d = Duration::new(5, 7); let b: [u32; 4] = unsafe { std::mem::transmute_copy(&d) }; println!("{} {} {}", b[0], b[1], b[2]);
    let e: Duration = unsafe { std::mem::transmute([9u32, 0, 3, 0]) }; println!("{e:?}");
    let mut x = d; let y = x; let p = &mut x as *mut Duration as *mut u64; unsafe { *p = 100; } println!("{x:?} {y:?} {d:?}");
    let mut o = Some(d); let q = &mut o as *mut _ as *mut u32; unsafe { *q.add(2) = 8; } println!("{o:?}"); println!("{}", std::mem::size_of::<Option<Duration>>());
}
}

mod part_s2 {
use std::ffi::{OsStr, OsString}; use std::path::PathBuf;
pub fn main() { more::go();
    let s = OsStr::new("abc"); let p = s as *const OsStr; println!("{:?}", unsafe { &*p }); let q = p as *const u8; println!("{}", unsafe { *q.add(1) });
    let t = p as *const str; println!("{}", unsafe { &*t }); println!("{} {}", std::mem::size_of_val(s), std::mem::align_of_val(s));
    let b: Box<OsStr> = OsString::from("xyz").into_boxed_os_str(); let r = Box::into_raw(b); println!("{:?}", unsafe { Box::from_raw(r) });
    let l: &mut OsStr = PathBuf::from("/a/b").leak().as_mut_os_str(); l.make_ascii_uppercase(); println!("{l:?}");
}
mod more { use std::ffi::*; use std::path::*; use std::mem::*; use std::rc::Rc;
  pub fn go() { println!("{} {} {} {}", size_of::<&OsStr>(), size_of::<&Path>(), size_of::<&CStr>(), size_of::<Box<Path>>());
  println!("{} {} {} {}", size_of::<Option<Rc<OsStr>>>(), size_of::<*const Path>(), size_of::<OsString>(), size_of::<PathBuf>()); println!("{} {}", size_of_val(Path::new("a/b")), size_of_val(c"abc")); } }
}

fn main() {
    part_w::main();
    part_y::main();
    part_s2::main();
}
