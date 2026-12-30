#[allow(deprecated)] fn w(n: u32) -> String { let mut buf: [u8; 10] = unsafe { std::mem::uninitialized() }; let mut i = 10; let mut n = n; loop { i -= 1; buf[i] = b'0' + (n % 10) as u8; n /= 10; if n == 0 { break } } std::str::from_utf8(&buf[i..]).unwrap().to_string() }
fn main() { println!("{}", w(1234)); println!("{}", unsafe { std::mem::uninitialized::<u16>() }); }
