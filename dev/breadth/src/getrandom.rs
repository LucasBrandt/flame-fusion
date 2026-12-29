//# getrandom = "0.4"
fn main() {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).unwrap();
    println!("{} {}", buf.len(), buf.iter().any(|b| *b != 0));
    let mut empty = [];
    println!("{:?}", getrandom::fill(&mut empty));
}
