//# num-complex = "0.4"
use num_complex::{Complex, Complex64, ComplexFloat};
fn main() {
    let a = Complex64::new(3.0, -4.0);
    println!("{a} {:?} {} {}", a, a.norm(), a.conj() * a);
    println!("{:.3} {:.2e}", a.sqrt(), a / Complex::new(0.0, 2.0));
    println!("{:?} {}", "1+2i".parse::<Complex<i32>>(), Complex::new(1, 2) + 5);
    println!("{:?} {:.4}", ComplexFloat::abs(a), Complex64::from_polar(2.0, 0.5).exp());
    println!("{:?}", [Complex::new(1, 1), Complex::i()].iter().sum::<Complex<i32>>());
}
