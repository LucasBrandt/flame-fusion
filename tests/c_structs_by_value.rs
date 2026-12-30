use std::ffi::{c_char, c_int, c_long, CStr};
#[repr(C)] #[derive(Clone, Copy, Debug, PartialEq)] struct Complex { re: f32, im: f32 }
#[repr(C)] #[derive(Clone, Copy, Debug)] struct Wide { parts: [f64; 2] }
#[repr(C)] #[derive(Debug)] struct Div { quot: c_int, rem: c_int }
#[repr(C)] #[derive(Debug, Default)] struct LDiv { quot: c_long, rem: c_long }
#[repr(C)] #[derive(Clone, Copy)] struct InAddr { s_addr: u32 }
#[repr(transparent)] #[derive(Clone, Copy, Debug)] struct Int(c_int);
#[repr(i32)] #[derive(Clone, Copy, Debug)] enum Sign { Minus = -1, Plus = 1 }
#[repr(C)] #[derive(Debug, Clone, Copy)] struct Wrapped { inner: Int, one: [i32; 1] }
unsafe extern "C" {
    fn csqrtf(z: Complex) -> Complex;
    fn cabsf(z: Complex) -> f32;
    fn cpow(a: Wide, b: Wide) -> Wide;
    fn cabs(z: Wide) -> f64;
    fn div(a: c_int, b: c_int) -> Div;
    fn ldiv(a: c_long, b: c_long) -> LDiv;
    fn inet_ntoa(a: InAddr) -> *const c_char;
    safe fn abs(x: Int) -> Int;
    #[link_name = "abs"] safe fn abs_sign(x: Sign) -> Sign;
}
fn main() {
    let z = Complex { re: -1., im: 0. };
    unsafe {
        let r = csqrtf(z); println!("{:?} {:?} {}", r, z, r == Complex { re: 0.0, im: 1.0 });
        println!("{}", cabsf(Complex { re: 3.0, im: 4.0 }));
        println!("{:?}", cpow(Wide { parts: [2.0, 0.0] }, Wide { parts: [3.0, 0.0] }));
        println!("{}", cabs(Wide { parts: [6.0, 8.0] }));
        let mut d = div(-17, 5); d.rem -= 1; println!("{:?}", d);
        let LDiv { quot, rem } = ldiv(1 << 40, 7); println!("{quot} {rem}");
        println!("{}", CStr::from_ptr(inet_ntoa(InAddr { s_addr: u32::from_ne_bytes([127, 0, 0, 1]) })).to_str().unwrap());
    }
    println!("{:?} {:?}", abs(Int(-5)), abs_sign(Sign::Minus));
    let all: Vec<Complex> = [1.0f32, 4.0, 9.0].iter().map(|&re| unsafe { csqrtf(Complex { re, im: 0.0 }) }).collect();
    println!("{:?}", all);
    let f: unsafe extern "C" fn(c_int, c_int) -> Div = div;
    println!("{:?}", unsafe { f(9, 4) });
}
