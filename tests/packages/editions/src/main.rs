// What the same code does depends on the edition of the crate it is in.
fn main() {
    println!("2018");
    e2018::run();
    println!("2021");
    e2021::run();
    println!("2024");
    e2024::run();
}
