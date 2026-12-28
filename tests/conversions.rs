// From, TryFrom, FromStr, and the errors they fail with.
use std::char::{CharTryFromError, ParseCharError};
use std::convert::Infallible;
use std::fmt::{Debug, Display};
use std::num::{IntErrorKind, ParseFloatError, ParseIntError, TryFromIntError};
use std::str::{FromStr, ParseBoolError, Utf8Error};

#[derive(Debug)]
enum Oops {
    Int(ParseIntError),
    Float(ParseFloatError),
    Narrow(TryFromIntError),
    Bool(ParseBoolError),
    Char(ParseCharError),
    Code(CharTryFromError),
    Slice(std::array::TryFromSliceError),
    Text(Utf8Error),
}

macro_rules! from_err {
    ($($e:ident $v:ident),*) => {$(impl From<$e> for Oops { fn from(e: $e) -> Self { Oops::$v(e) } })*};
}
from_err!(ParseIntError Int, ParseFloatError Float, TryFromIntError Narrow, ParseBoolError Bool, ParseCharError Char,
    CharTryFromError Code, Utf8Error Text);
impl From<std::array::TryFromSliceError> for Oops {
    fn from(e: std::array::TryFromSliceError) -> Self {
        Oops::Slice(e)
    }
}

#[derive(Debug, PartialEq)]
struct Even(u32);
impl TryFrom<i64> for Even {
    type Error = String;
    fn try_from(n: i64) -> Result<Self, Self::Error> {
        if n % 2 == 0 { u32::try_from(n).map(Even).map_err(|e| e.to_string()) } else { Err(format!("{n} is odd")) }
    }
}

fn go(step: usize) -> Result<String, Oops> {
    Ok(match step {
        0 => "12x".parse::<i32>()?.to_string(),
        1 => "1.2.3".parse::<f64>()?.to_string(),
        2 => u8::try_from(300i32)?.to_string(),
        3 => "yes".parse::<bool>()?.to_string(),
        4 => "ab".parse::<char>()?.to_string(),
        5 => char::try_from(0xD800u32)?.to_string(),
        6 => {
            let a: [u8; 4] = [1u8, 2, 3][..].try_into()?;
            format!("{:?}", a)
        }
        7 => std::str::from_utf8(&[b'a', 0xE2, 0x82])?.to_string(),
        _ => {
            let n: i8 = (-129i64).try_into()?;
            n.to_string()
        }
    })
}

fn show<T: Debug, E: Debug + Display>(r: Result<T, E>) {
    match r {
        Ok(x) => println!("ok {x:?}"),
        Err(e) => println!("{e} / {e:?} / {e:#?}"),
    }
}

fn parse_all<T: FromStr>(items: &[&str]) -> Vec<Option<T>> {
    items.iter().map(|s| s.parse().ok()).collect()
}

fn main() {
    for i in 0..9 {
        match go(i) {
            Ok(s) => println!("{s}"),
            Err(e) => println!("{e:?}\n{e:#?}"),
        }
    }
    show("".parse::<u8>());
    show("-1".parse::<u8>());
    show("-129".parse::<i8>());
    show("256".parse::<u8>());
    show("".parse::<f32>());
    show("".parse::<char>());
    show("true".parse::<bool>());
    show(u8::try_from('é'));
    show(u8::try_from('Ā'));
    show(u16::try_from('😀'));
    show(char::try_from(65u8));
    show(u64::try_from(-5i8));
    show(usize::try_from(-5i32));
    show(i32::try_from(u64::MAX));
    let same: Result<u16, Infallible> = u16::try_from(5u8);
    println!("{same:?}");
    let wide: Result<i64, _> = 7u32.try_into();
    println!("{}", i64::from(7u32) + wide.unwrap_or_else(|e: Infallible| match e {}));

    match "99999999999".parse::<i32>().map_err(|e| e.kind().clone()) {
        Err(IntErrorKind::PosOverflow) => println!("too big"),
        other => println!("{other:?}"),
    }
    let kinds: Vec<_> = ["", "x", "-", "300", "5"].iter().map(|s| u8::from_str_radix(s, 10).err().map(|e| e.kind().to_owned())).collect();
    println!("{kinds:?} {}", kinds[0] == Some(IntErrorKind::Empty));

    let e: Result<Even, _> = 6i64.try_into();
    println!("{e:?} {:?} {:?}", Even::try_from(7), Even::try_from(-2i64));

    let v = vec![1, 2, 3];
    let back: Result<[i32; 2], Vec<i32>> = v.try_into();
    println!("{back:?}");
    let [a, b, c] = <[i32; 3]>::try_from(back.unwrap_err()).unwrap();
    println!("{a} {b} {c}");
    let bytes = [1u8, 0, 0, 0, 2, 0, 0, 0];
    println!("{}", u32::from_le_bytes(bytes[4..8].try_into().unwrap()) + u32::from_be_bytes(bytes[..4].try_into().unwrap()));
    let r: Result<&[u8; 3], _> = bytes[..4].try_into().map_err(|e: std::array::TryFromSliceError| e.to_string());
    println!("{r:?}");

    println!("{:?} {:?}", parse_all::<i64>(&["1", "+2", "0x3", "-4"]), parse_all::<char>(&["a", "é", "ab", ""]));
    println!("{:?}", parse_all::<f64>(&["1", ".5", "5.", ".", "1e3", "1e", "inf", "-Infinity", "NaN", "+nan", "infinit", "1_0", " 1", "e5", "+.5e-2"]));
    println!("{} {} {}", u32::from('é'), char::from(200u8), u8::from(true));
    println!("{} {} {}", f64::from(3u8), f64::from(1.5f32), i128::from(u64::MAX));

    for bad in [&[0xff_u8][..], &[b'h', b'i', 0xc3], &[0xe2, 0x28, 0xa1], &[0xf0, 0x9f, 0x98], &[0xf0, 0x9f, 0x98, 0x41], &[0xc0, 0x80], &[0xed, 0xa0, 0x80], &[0xf5]] {
        let e = std::str::from_utf8(bad).unwrap_err();
        println!("{e} {:?} {:?}", e.valid_up_to(), e.error_len());
        let e = String::from_utf8(bad.to_vec()).unwrap_err();
        println!("{e} {:?} {:?} {:?}", e.utf8_error(), e.as_bytes(), String::from_utf8_lossy(bad));
    }
    println!("{:?}", String::from_utf8(vec![b'x', 0xff]));
    println!("{:?} {:?}", String::from_utf16(&[0x48, 0xd800]), String::from_utf16_lossy(&[0x48, 0xd800, 0x49]));
    for c in char::decode_utf16([0x48, 0xd83d, 0xde00, 0xdc00, 0xd800, 0x49]) {
        match c {
            Ok(c) => print!("{c} "),
            Err(e) => print!("[{e} {:x} {e:?}] ", e.unpaired_surrogate()),
        }
    }
    println!();
}
