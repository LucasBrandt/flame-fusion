// A program that needs a large stack starts itself once more with variables that Ruby reads. They are none of the program's.
fn depth(n: u64) -> u64 {
    if n == 0 { 0 } else { 1 + depth(n - 1) }
}

fn main() {
    println!("{}", depth(50_000));
    println!("{:?}", std::env::vars().filter(|(k, _)| k.contains("STACK_SIZE")).collect::<Vec<_>>());
    println!("{}", std::env::vars_os().any(|(k, _)| k == "PATH"));
    println!("{:?}", std::env::args().skip(1).next());
}
