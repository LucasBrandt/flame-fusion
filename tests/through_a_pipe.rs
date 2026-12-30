// exit: 101
// piped into Ruby, which then cannot look the program up to see where in a line something went wrong. One this large has itself at hand.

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
    println!("{} {:?}", DATA.len() > 300_000, LINES.lines().collect::<Vec<_>>());
    println!("{}", depth(50));
    let caught = std::panic::catch_unwind(|| pick(&[1, 2, 3], 0));
    println!("{}", caught.is_err());
    let at = depth(7) as usize;
    println!("{}", pick(&[1, 2, 3], at));
}
