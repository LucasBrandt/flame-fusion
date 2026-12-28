#[derive(Debug, Clone, Copy, PartialEq)]
struct V {
    x: f32,
    y: f32,
}
impl V {
    fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}
fn mean(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len() as f32
}
fn main() {
    let a = 0.1f32;
    let b: f32 = 0.2;
    println!("{} {:?} {}", a + b, a * 3.0, a as f64);
    println!("{} {}", 16777216.0f32 + 1.0, 1.0f32 / 3.0);
    println!("{:?} {}", V { x: 3.0, y: 4.1 }, V { x: 1.0, y: 2.0 }.len());
    println!("{} {:.3} {:?}", mean(&[1.1, 2.2, 3.3]), 2.0f32 / 7.0, f32::MAX);
    println!("{} {} {}", 1e10f32, 1e-10f32, f32::EPSILON);
    let mut t = 0.0f32;
    for i in 0..1000 {
        t += 0.1 * i as f32;
    }
    println!("{}", t);
    println!("{} {}", 2.9f32 as i32, (0.1f32 + 0.2) as f64 == 0.3);
    println!("{:?} {}", vec![0.5f32, 1.0], 100000000.0f32);
    println!("{} {} {}", 3.7f32.floor(), 2.5f32.powi(3), 1.0f32.exp());
    println!("{:?} {}", (1.5f32).max(0.5), std::f32::consts::PI);
    println!("{}", 16777217i32 as f32);
    println!("{:e} {}", 1234.5f32, 0.3f32 < 0.30000001f32);
    println!("{:#x} {}", 1.0f32.to_bits(), f32::from_bits(0x40490fdb));
}
