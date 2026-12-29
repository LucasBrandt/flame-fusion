//# half = "2"
use half::{bf16, f16};
fn main() {
    let a = f16::from_f32(1.5);
    println!("{a} {:?} {:x}", a + f16::ONE, a.to_bits());
    println!("{} {} {}", f16::from_f32(65536.0), f16::MIN_POSITIVE_SUBNORMAL, f16::from_f64(0.1));
    println!("{} {:?}", bf16::from_f32(3.14159), f16::PI.partial_cmp(&f16::NAN));
    println!("{:?}", "2.25".parse::<f16>().unwrap() * f16::from(2u8));
}
