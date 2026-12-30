// exit: 101
// A program so large that Ruby would take a while to read it, and that needs a large stack: what comes out starts with a few
// lines of its own, an __END__ and only then the program. Nobody may notice.
use std::io::Read;

const DATA: &str = include_str!("../runtime/rust.rb");
const LINES: &str = "one
__END__
two é";

fn depth(n: u64) -> u64 {
    if n == 0 { 0 } else { 1 + depth(n - 1) }
}

fn pick(v: &[u8], i: usize) -> u8 {
    v[i.wrapping_sub(1)]
}

fn main() {
    let mut said = String::new();
    std::io::stdin().read_to_string(&mut said).unwrap();
    println!("{:?} {}", said, std::env::args().count());
    println!("{} {:?}", DATA.len() > 300_000, LINES.lines().collect::<Vec<_>>());
    println!("{}", depth(50_000));
    let caught = std::panic::catch_unwind(|| pick(&[1, 2, 3], 0));
    println!("{}", caught.is_err());
    let at = depth(7) as usize;
    println!("{}", pick(&[1, 2, 3], at));
}
