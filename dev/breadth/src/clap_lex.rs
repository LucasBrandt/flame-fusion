//# clap_lex = "1"
fn main() {
    let raw = clap_lex::RawArgs::new(["bin", "-ab=3", "--long=val", "--", "rest", "--not"]);
    let mut c = raw.cursor();
    raw.next(&mut c);
    while let Some(arg) = raw.next(&mut c) {
        if arg.is_escape() {
            println!("{:?}", raw.remaining(&mut c).collect::<Vec<_>>());
        } else if let Some((long, v)) = arg.to_long() {
            println!("--{long:?} {v:?}");
        } else if let Some(mut s) = arg.to_short() {
            while let Some(f) = s.next_flag() {
                println!("-{f:?}");
                if f == Ok('b') {
                    println!("{:?}", s.next_value_os());
                }
            }
        }
    }
}
