// What a Box, an Rc or an Arc made of a Cow holds is what was in the Cow, not the Cow.
use std::borrow::Cow;
use std::ffi::{CStr, OsStr};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

macro_rules! both {
    ($value:expr, $($ty:ty),+) => {$(
        for x in [<$ty>::from(Cow::Borrowed($value)), <$ty>::from(Cow::Owned($value.to_owned()))] {
            assert_eq!($value, &*x);
            println!("{} {} {:?}", $value == &*x, &*x == $value, x);
        }
        let y: $ty = Cow::Borrowed($value).into();
        println!("{} {}", $value == &*y, &*y != $value);
    )+};
}

fn main() {
    let list: &[i32] = &[1, 2, 3];
    both!(list, Box<[i32]>, Rc<[i32]>, Arc<[i32]>);
    both!("hello", Box<str>, Rc<str>, Arc<str>);
    let c = CStr::from_bytes_with_nul(b"hello\0").unwrap();
    both!(c, Box<CStr>, Rc<CStr>, Arc<CStr>);
    both!(OsStr::new("os"), Box<OsStr>, Rc<OsStr>, Arc<OsStr>);
    both!(Path::new("a/b"), Box<Path>, Rc<Path>, Arc<Path>);
    let owned = vec![1, 2];
    let rc: Rc<[i32]> = Rc::from(Cow::<[i32]>::Owned(owned));
    println!("{} {}", rc.len(), rc.iter().sum::<i32>());
}
