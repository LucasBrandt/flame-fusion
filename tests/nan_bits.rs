// NaNs keep their bits, quiet or not.
fn main() {
    let m = f64::NAN.to_bits() ^ 0x000a_aaaa_aaaa_aaaa; let n = f64::from_bits(m); println!("{:x} {:x} {}", m, n.to_bits(), n.is_nan());
    println!("{:x} {:x}", n.next_up().to_bits(), n.next_down().to_bits());
    let s = f64::from_bits(0x7ff0_0000_0000_0001); println!("{} {:x} {:x}", s.is_nan(), s.to_bits(), s.next_down().to_bits());
    let m = f32::NAN.to_bits() ^ 0x002a_aaaa; let n = f32::from_bits(m); println!("{:x} {:x} {:x} {:x}", m, n.to_bits(), n.next_up().to_bits(), n.next_down().to_bits());
    let s = f32::from_bits(0x7f80_0001); println!("{} {:x} {:x} {:?}", s.is_nan(), s.to_bits(), (-s).to_bits(), s.total_cmp(&f32::NAN));
    println!("{:?} {:?}", (-s).total_cmp(&-f32::NAN), s.total_cmp(&s));
    println!("{:x} {:x}", f64::NAN.copysign(-1.0).to_bits(), (-f64::NAN).abs().to_bits());
    println!("{:x} {:x}", f64::INFINITY.next_up().to_bits(), f64::MIN.next_down().to_bits());
    let a = [f64::from_bits(0x7ff8_0000_0000_1234), 1.0]; println!("{:x}", a[0].to_bits());
}
