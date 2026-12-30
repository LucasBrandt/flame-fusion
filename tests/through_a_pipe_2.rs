// exit: 101
// piped into Ruby, which keeps no text of that to look up where in a line a call is
fn pick(v: &[u8], i: usize) -> u8 { v[i.wrapping_sub(1)] + v[0] }
fn main() {
    let v = [1, 2, 3];
    let c = std::panic::catch_unwind(|| pick(&[1, 2, 3], 0));
    println!("{} é", c.is_err());
    let s: Vec<u32> = "1 2 x".split(' ').map(|x| x.parse::<u32>().unwrap()).filter(|x| x.checked_sub(1).unwrap() < 9).collect();
    println!("{:?} {:?}", v, s);
}
