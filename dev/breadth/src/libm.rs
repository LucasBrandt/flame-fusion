//# libm = "0.2"
fn main() {
    for x in [0.5f64, 1.0, -2.25, 100.0] {
        println!("{:?} {:?} {:?} {:?}", libm::sin(x), libm::exp(x), libm::cbrt(x), libm::floor(x));
    }
    println!("{:?} {:?} {:?}", libm::sqrtf(2.0), libm::hypot(3.0, 4.0), libm::frexp(10.0));
    println!("{:?} {:?} {:?}", libm::tgamma(5.5), libm::erf(0.3), libm::pow(2.0, 0.5));
    println!("{:?} {:?}", libm::fmod(7.5, 2.0), libm::remquo(7.5, 2.0));
}
