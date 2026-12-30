// Who can be compared with whom, when a bound asks: a derived PartialEq is one with the type itself.
#![allow(dead_code)]
use std::borrow::Cow;
use std::collections::*;
use std::marker::PhantomData;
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
macro_rules! ask {
    ($($a:ty, $b:ty;)*) => { $({ let q = Ask::<$a, $b>(PhantomData, PhantomData); println!("{} | {}: {} {}", stringify!($a), stringify!($b), q.eq(), q.ord()); })* };
}

#[derive(PartialEq, PartialOrd)]
struct Both(i32);
#[derive(PartialEq)]
struct Eq1(i32);
struct None1;
#[derive(PartialEq, PartialOrd)]
struct Of<T>(T);
#[derive(PartialEq, PartialOrd)]
enum Kind<T> {
    A(T),
    B,
}
#[derive(PartialEq)]
struct Mixed(i32);
impl PartialEq<i32> for Mixed {
    fn eq(&self, o: &i32) -> bool {
        self.0 == *o
    }
}
impl PartialOrd<i32> for Mixed {
    fn partial_cmp(&self, o: &i32) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(o)
    }
}
struct ByHand;
impl PartialEq<str> for ByHand {
    fn eq(&self, _: &str) -> bool {
        true
    }
}

struct One<T: ?Sized>(PhantomData<T>);
macro_rules! probes {
    ($($p:ident $q:ident $b:path;)*) => { $(
        impl<T: ?Sized + $b> One<T> { fn $p(&self) -> &'static str { stringify!($p) } }
        trait $q { fn $p(&self) -> &'static str { "-" } }
        impl<T: ?Sized> $q for One<T> {}
    )* };
}
probes! { peq Q1 PartialEq; pord Q2 PartialOrd; clone Q3 Clone; copy Q4 Copy; debug Q5 std::fmt::Debug; default Q6 Default; hash Q7 std::hash::Hash; eq Q8 Eq; ord Q9 Ord; }
macro_rules! one {
    ($($a:ty;)*) => { $({ let q = One::<$a>(PhantomData); println!("{}: {} {} {} {} {} {} {} {} {}", stringify!($a), q.peq(), q.pord(), q.clone(), q.copy(), q.debug(), q.default(), q.hash(), q.eq(), q.ord()); })* };
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct All<T>(T);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Any2<T, const N: usize> {
    A(T),
    B,
}

fn main() {
    one! { Both; Eq1; None1; Mixed; ByHand; Of<i32>; Of<None1>; Of<Eq1>; All<i32>; All<f64>; All<String>; All<None1>; All<Both>; All<All<None1>>; Any2<i32, 3>; Any2<None1, 3>; Any2<f32, 0>; Any2<Vec<i32>, 0>; Vec<ByHand>; Option<ByHand>; &ByHand; Box<ByHand>; Rc<None1>; Rc<Both>; }
    ask! {
        Both, Both; Both, i32; Both, Eq1; Both, &Both; Eq1, Eq1; Eq1, Both; None1, None1; Both, Of<i32>;
        Of<i32>, Of<i32>; Of<i32>, Of<i64>; Of<None1>, Of<None1>; Of<Eq1>, Of<Eq1>; Of<Both>, Of<Both>; Of<Both>, Of<Eq1>;
        Kind<i32>, Kind<i32>; Kind<i32>, Kind<u8>; Kind<Eq1>, Kind<Eq1>; Kind<i32>, Of<i32>; Kind<i32>, i32;
        Mixed, Mixed; Mixed, i32; Mixed, i64; i32, Mixed; ByHand, str; ByHand, ByHand; ByHand, String;
        &Both, &Both; &&Both, &&Both; &&Both, &Both; &Both, Both; &Both, &Eq1; &mut Both, &mut Both; &mut Both, &Both; &Both, &mut Both;
        Vec<Both>, Vec<Both>; Vec<Both>, Vec<Eq1>; Vec<Mixed>, Vec<i32>; Vec<Eq1>, Vec<Eq1>; Option<Both>, Option<Both>; Option<Both>, Both; Option<Mixed>, Option<i32>;
        Box<Both>, Box<Both>; Box<Both>, Both; Rc<Both>, Rc<Both>; Rc<Both>, Both; Box<Eq1>, Box<Eq1>; [Both], [Both]; [Both; 2], [Both; 2]; [Both; 2], [Both];
        (Both, i32), (Both, i32); (Both, i32), (Both, i64); (Both, i32), Both;
    }
    println!("--- std");
    ask! {
        i32, i32; &&str, &str; &&str, String; &&str, &&str; i32, i64; i32, f64; f64, f64; u8, char; char, char; bool, bool; (), (); i32, &i32; &i32, &i32; &i32, i32; &i32, &i64;
        String, String; String, str; String, &str; str, String; &str, String; &str, str; str, str; &str, &str; String, char; String, i32;
        Cow<str>, str; Cow<str>, &str; Cow<str>, String; String, Cow<str>; Cow<str>, Cow<str>; str, i32;
        Vec<i32>, Vec<i32>; Vec<i32>, Vec<i64>; Vec<i32>, [i32]; Vec<i32>, &[i32]; Vec<i32>, [i32; 2]; [i32], Vec<i32>; [i32; 2], Vec<i32>; [i32; 2], [i32; 2]; [i32; 2], [i32; 3]; [i32], [i32; 2];
        VecDeque<i32>, Vec<i32>; VecDeque<i32>, VecDeque<i32>; Vec<i32>, VecDeque<i32>; Vec<i32>, i32; Option<i32>, i32; Option<i32>, Option<i64>; Option<i32>, Option<i32>;
        HashMap<i32, i32>, HashMap<i32, i32>; HashMap<i32, i32>, BTreeMap<i32, i32>; BTreeMap<i32, i32>, BTreeMap<i32, i32>; HashSet<i32>, HashSet<i32>; Result<i32, i32>, Result<i32, i32>; Result<i32, i32>, Option<i32>;
        std::path::Path, std::path::PathBuf; std::path::PathBuf, std::path::Path; std::path::Path, str; std::path::Path, std::ffi::OsStr; std::ffi::OsString, str; std::ffi::OsStr, std::ffi::OsString; std::path::PathBuf, String;
        std::time::Duration, std::time::Duration; std::time::Duration, i32; std::cmp::Ordering, std::cmp::Ordering;
        std::ops::Range<i32>, std::ops::Range<i32>; Box<i32>, Box<i32>; Box<i32>, i32; std::net::IpAddr, std::net::Ipv4Addr; std::net::IpAddr, std::net::IpAddr;
    }
}
