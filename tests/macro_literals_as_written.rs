macro_rules! m { ("a") => { println!("a") }; (r"a") => { println!("raw a") }; (b"a") => { println!("bytes") }; ('a') => { println!("char") }; (97u8) => { println!("97") }; (b'a') => { println!("b'a'") };
 (0x10) => { println!("hex") }; (16) => { println!("sixteen") }; (1_6) => { println!("1_6") }; (1.0) => { println!("1.0") }; (1.) => { println!("1.") }; ("\x61") => { println!("escaped") }; ($t:tt) => { println!("?{}", stringify!($t)) }; }
macro_rules! pass { ($t:tt) => { m!($t) } }
fn main() { m!("a"); m!(r"a"); m!(r#"a"#); m!(b"a"); m!('a'); m!(97u8); m!(b'a'); m!(0x10); m!(16); m!(1_6); m!(1.0); m!(1.); m!("\x61"); m!(1.00); pass!("a"); pass!(r"a"); pass!(0x10); pass!('\x61'); }
