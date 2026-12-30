// Methods of std's that hardly anybody calls, alone and next to a trait of the program's that has the same names.
#![allow(deprecated)]
use std::alloc::Layout;
use std::cell::Cell;
use std::error::Error;
use std::ffi::{CStr, CString};
use std::fmt;
use std::mem::MaybeUninit;

#[derive(Debug)]
struct Plain(std::num::ParseIntError);
impl fmt::Display for Plain {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "plain {}", f.flags())
    }
}
impl Error for Plain {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug)]
struct Own {
    cause: i32,
}
impl fmt::Display for Own {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "own {}", self.cause)
    }
}
impl Error for Own {
    fn cause(&self) -> Option<&dyn Error> {
        println!("asked");
        None
    }
}

fn whole() {
    let e: Box<dyn Error> = Box::new(Plain("x".parse::<i32>().unwrap_err()));
    println!(
        "{:?} {e} {e:+} {e:#} {e:-} {e:05} {e:+#07}",
        e.cause().map(|c| c.to_string())
    );
    let e: Box<dyn Error> = Box::new(Own { cause: 3 });
    println!("{:?} {:?} {e}", e.cause().is_none(), e.source().is_none());
    println!("{:?}", fmt::Error.cause().is_none());

    let c = Cell::new([1, 2, 3]);
    let array: &[Cell<i32>; 3] = c.as_ref();
    let slice: &[Cell<i32>] = c.as_ref();
    array[1].set(7);
    slice[2].swap(&array[0]);
    println!("{} {:?}", slice.len(), c.get());

    let m = MaybeUninit::new([1, 2, 3]);
    let array: &[MaybeUninit<i32>; 3] = m.as_ref();
    let slice: &[MaybeUninit<i32>] = m.as_ref();
    println!("{} {}", unsafe { array[1].assume_init() }, slice.len());

    let text = CString::new("hello").unwrap();
    let all: &CStr = std::ops::Index::index(&text, ..);
    println!("{:?} {:?} {:?}", all, &all[2..], &text[..]);

    let l = Layout::new::<u8>();
    println!(
        "{:?} {:?}",
        l.extend_packed(Layout::new::<u32>()),
        l.extend_packed(Layout::from_size_align(isize::MAX as usize, 1).unwrap())
            .is_err()
    );

    let mut numbers = [1, 2, 3, 4];
    let p = &raw mut numbers[..];
    println!("{:?} {:?}", p.cast_const().as_array::<3>(), unsafe {
        p.as_mut_array::<4>().map(|a| (*a)[3])
    });
    3.assert_receiver_is_total_eq();
    "x".assert_receiver_is_total_eq();
}

mod mine {
    use std::alloc::Layout;
    pub trait Mine {
        fn cause(&self) -> &str {
            "mine"
        }
        fn flags(&self) -> &str {
            "mine"
        }
        fn extend_packed(&self, _: Layout) -> &str {
            "mine"
        }
        fn as_array<const N: usize>(&self) -> &str {
            "mine"
        }
        fn as_mut_array<const N: usize>(&self) -> &str {
            "mine"
        }
        fn next_if_map<F>(&mut self, _: F) -> &str {
            "mine"
        }
        fn next_if_map_mut<F>(&mut self, _: F) -> &str {
            "mine"
        }
        fn assert_receiver_is_total_eq(&self) -> &str {
            "mine"
        }
    }
    impl<T: ?Sized> Mine for T {}
}

struct Asked;
impl fmt::Display for Asked {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let n: u32 = f.flags();
        write!(f, "{n}")
    }
}

fn beside() {
    use mine::Mine;
    println!("{} {}", 1.cause(), "x".flags());
    println!(
        "{:?}",
        Layout::new::<u8>()
            .extend_packed(Layout::new::<u8>())
            .is_ok()
    );
    println!(
        "{} {}",
        1.extend_packed(Layout::new::<u8>()),
        vec![1].next_if_map(1)
    );
    let list = [1, 2];
    println!("{:?}", (&raw const list[..]).as_array::<2>().is_some());
    println!("{}", (&raw const list).as_array::<2>());
    let mut it = [1, 2, 3].into_iter().peekable();
    println!(
        "{:?} {:?}",
        it.next_if_map(|x| if x < 2 { Ok(x * 10) } else { Err(x) }),
        it.next_if_map_mut(|x| Some(*x + 5))
    );
    println!("{}", [1].iter().next_if_map(1));
    println!("{} {:+}", Asked, Asked);
    println!("{}", 1.5f64.assert_receiver_is_total_eq());
    let e: Box<dyn Error> = Box::new(Own { cause: 4 });
    println!("{}", e.cause());
}

fn main() {
    whole();
    beside();
}
