//# zmij = "1"
fn main() {
    let mut b = zmij::Buffer::new();
    for x in [1.234, 0.1, 1e300, 5e-324, 123456789.0, -0.0] {
        println!("{}", b.format(x));
    }
    println!("{} {}", b.format(0.3f32), zmij::Buffer::new().format_finite(2.5f64));
    println!("{}", b.format(f64::NAN));
}
