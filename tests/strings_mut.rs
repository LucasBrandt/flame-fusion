// Text that is changed in place, by the slice or by the byte, and text that arrives broken.
use std::borrow::Cow;
use std::str::FromStr;

fn clean(s: &str) -> Cow<'_, str> {
    if s.contains(' ') { Cow::Owned(s.replace(' ', "_")) } else { Cow::Borrowed(s) }
}
fn made<T: From<u8>>(x: u8) -> T { From::from(x) }
#[derive(Debug)]
struct Wrapped(Box<dyn std::error::Error>);
fn fails(s: &str) -> Result<i32, Wrapped> {
    match s.parse::<i32>() { Ok(v) => Ok(v), Err(e) => Err(Wrapped(From::from(e))) }
}

fn main() {
    for b in [&b"plain"[..], b"a\xffb\xe2\x82", b"\xf0\x90\x80", b"", b"\xc3\xa9\xed\xa0\x80z"] {
        let c = String::from_utf8_lossy(b);
        let kind = match &c { Cow::Borrowed(_) => "borrowed", Cow::Owned(_) => "owned" };
        println!("{c} {c:?} {kind} {} {} {}", c.len(), c == "plain", c.to_uppercase());
        println!("{:?}", b.utf8_chunks().map(|c| (c.valid().to_string(), c.invalid().to_vec())).collect::<Vec<_>>());
        let owned: String = c.into_owned();
        println!("{owned} {}", String::from_utf8_lossy_owned(b.to_vec()));
    }
    for s in ["a b", "ab"] {
        let mut c = clean(s);
        println!("{} {}", matches!(c, Cow::Borrowed(_)), &c == "ab");
        c.to_mut().push('!');
        c += "x";
        let d = c.clone() + "y";
        println!("{c} {d:?} {} {}", c.len(), c.starts_with('a'));
    }
    let mut s = String::from("hello wörld");
    s[0..1].make_ascii_uppercase();
    if let Some(w) = s.get_mut(6..) { w.make_ascii_uppercase(); }
    println!("{s} {:?}", s.get_mut(8..9).is_none());
    {
        let (a, b) = s.split_at_mut(3);
        a.make_ascii_lowercase();
        b.make_ascii_uppercase();
        println!("{a}|{b}");
    }
    println!("{s}");
    unsafe {
        let bytes = s.as_bytes_mut();
        bytes[0] = b'J';
        bytes[1..3].copy_from_slice(b"ur");
        println!("{}", bytes.len());
    }
    println!("{s}");
    let mut raw = *b"shout";
    std::str::from_utf8_mut(&mut raw).unwrap().make_ascii_uppercase();
    println!("{raw:?} {}", std::str::from_utf8(&raw).unwrap());
    println!("{:?} {:?}", String::from_utf16le(&[0x48, 0, 0x69, 0]), String::from_utf16be(&[0, 0x48, 0xd8]).map_err(|e| e.to_string()));
    println!("{:?} {:?}", String::from_utf16be_lossy(&[0, 0x48, 0xd8, 0, 0]), String::from_utf16le(&[0, 0xd8]).map_err(|e| e.to_string()));
    let x: Result<bool, _> = FromStr::from_str("true");
    println!("{x:?} {} {:?}", made::<u64>(7) + made::<u64>(1), made::<char>(65));
    println!("{:?} {:?}", fails("12"), fails("zz"));
    println!("{} {} {:?}", b'\n'.escape_ascii(), b"a\x00\"\xff'\\".escape_ascii(), b" x y ".trim_ascii());
    println!("{:?} {}", std::ascii::escape_default(b'\t').collect::<Vec<u8>>(), std::ascii::escape_default(b'\x9d'));
    println!("{:?} {:?}", "\u{301}a\u{301}".escape_debug().to_string(), "\u{301}".escape_default().collect::<String>());
    println!("{} {}", "a".cmp("B") as i32, "é" > "z");
    let v: Vec<&str> = "k=v=w".splitn(2, '=').collect();
    if let [k, rest] = v[..] { println!("{k} {rest}"); }
    let mut out = String::with_capacity(8);
    for (i, w) in ["x", "y"].iter().enumerate() { if i > 0 { out.push_str(", "); } out.push_str(w); }
    println!("{out} {}", out.capacity() >= 8);
}
