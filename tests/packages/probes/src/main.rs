fn main() {
    println!("{} {} {}", cfg!(has_nothing), cfg!(has_std), cfg!(has_nonesuch));
    println!("{} {}", cfg!(has_u128), cfg!(has_u256));
    println!("{}", env!("TOOLS"));
}
