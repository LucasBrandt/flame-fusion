// Which of std's texts, paths and lists can be compared with which: every one of them with every other.
#![allow(dead_code)]
use std::borrow::Cow;
use std::collections::*;
use std::ffi::*;
use std::marker::PhantomData;
use std::path::*;
use std::rc::Rc;

struct Ask<T: ?Sized, U: ?Sized>(PhantomData<T>, PhantomData<U>);
impl<T: ?Sized + PartialEq<U>, U: ?Sized> Ask<T, U> {
    fn eq(&self) -> &'static str {
        "eq"
    }
}
impl<T: ?Sized + PartialOrd<U>, U: ?Sized> Ask<T, U> {
    fn ord(&self) -> &'static str {
        "ord"
    }
}
trait Otherwise {
    fn eq(&self) -> &'static str {
        "-"
    }
    fn ord(&self) -> &'static str {
        "-"
    }
}
impl<T: ?Sized, U: ?Sized> Otherwise for Ask<T, U> {}
// One line for each type, with what it can be compared with, and `<` if it has an order with it as well.
macro_rules! each {
    ([$($a:ty),*] $with:tt) => { $(row!($a, $with);)* };
}
macro_rules! row {
    ($a:ty, [$($b:ty),*]) => {
        print!("{}:", stringify!($a));
        $({
            let q = Ask::<$a, $b>(PhantomData, PhantomData);
            if q.eq() == "eq" || q.ord() == "ord" {
                print!(" {}{}{},", if q.eq() == "eq" { "" } else { "not " }, stringify!($b), if q.ord() == "ord" { " <" } else { "" });
            }
        })*
        println!();
    };
}

fn main() {
    each! {
        [
            str, &str, &mut str, String, Cow<str>, &String, Path, &Path, PathBuf, Cow<Path>, OsStr, &OsStr, OsString, Cow<OsStr>,
            CStr, CString, &CStr, Cow<CStr>, char
        ]
        [
            str, &str, &mut str, String, Cow<str>, &String, Path, &Path, PathBuf, Cow<Path>, OsStr, &OsStr, OsString, Cow<OsStr>,
            CStr, CString, &CStr, Cow<CStr>, char
        ]
    }
    each! {
        [
            Vec<i32>, [i32], &[i32], &mut [i32], [i32; 2], &[i32; 2], &mut [i32; 2], [i32; 3], VecDeque<i32>, LinkedList<i32>,
            Cow<[i32]>, &Vec<i32>, Box<[i32]>, Vec<u8>, BinaryHeap<i32>, HashSet<i32>, BTreeSet<i32>, Rc<[i32]>
        ]
        [
            Vec<i32>, [i32], &[i32], &mut [i32], [i32; 2], &[i32; 2], &mut [i32; 2], [i32; 3], VecDeque<i32>, LinkedList<i32>,
            Cow<[i32]>, &Vec<i32>, Box<[i32]>, Vec<u8>, BinaryHeap<i32>, HashSet<i32>, BTreeSet<i32>, Rc<[i32]>
        ]
    }
}
