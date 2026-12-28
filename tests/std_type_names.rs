use std::any::type_name;
macro_rules! names { ($($t:ty),* $(,)?) => { $(println!("{}", type_name::<$t>());)* } }
fn main() {
    names!(std::sync::mpsc::Sender<i32>, std::io::Error, std::net::Ipv4Addr, std::thread::JoinHandle<i32>, std::any::TypeId, std::task::Poll<u8>, std::string::FromUtf8Error, std::num::ParseFloatError);
    names!(Box<dyn std::error::Error>, dyn std::fmt::Display, std::str::Utf8Error, std::ffi::OsString, std::sync::Barrier, dyn std::io::Write, dyn std::fmt::Write, dyn AsRef<str>, dyn PartialEq<i32>, dyn ToString);
    names!(std::fmt::Error, std::time::Duration, std::path::PathBuf, std::rc::Weak<i32>, std::sync::Weak<i32>, dyn std::fmt::Debug + Send + Sync, dyn Sync + std::fmt::Debug + Send, Box<dyn std::any::Any + Send>);
    names!(&'static (dyn std::fmt::Display + Sync), [Option<&'static str>; 3], std::io::Cursor<Vec<u8>>, std::path::Component, std::sync::TryLockError<i32>, std::cmp::Reverse<i32>, std::pin::Pin<Box<dyn std::fmt::Debug + Unpin>>);
}
