// The few instructions that crates of numbers write out themselves, on this processor.
#[cfg(target_arch = "aarch64")]
mod inst {
    use std::arch::{aarch64::*, asm};
    macro_rules! two { ($($name:ident $t:ty, $text:literal;)*) => { $(pub fn $name(a: $t, b: $t) -> $t { let r: $t; unsafe { asm!($text, out(vreg) r, in(vreg) a, in(vreg) b, options(pure, nomem, nostack)); } r })* }; }
    two! { add_h u16, "fadd {0:h}, {1:h}, {2:h}"; sub_h u16, "fsub {0:h}, {1:h}, {2:h}"; mul_h u16, "fmul {0:h}, {1:h}, {2:h}"; div_h u16, "fdiv {0:h}, {1:h}, {2:h}"; add_s f32, "fadd {0:s}, {1:s}, {2:s}"; div_d f64, "fdiv {0:d}, {1:d}, {2:d}"; }
    pub fn sqrt(mut x: f64) -> f64 { unsafe { asm!("fsqrt {x:d}, {x:d}", x = inout(vreg) x, options(nomem, nostack, pure)); } x }
    pub fn sqrtf(mut x: f32) -> f32 { unsafe { asm!("fsqrt {x:s}, {x:s}", x = inout(vreg) x, options(nomem, nostack, pure)); } x }
    pub fn rint(mut x: f64) -> f64 { unsafe { asm!("frintn {x:d}, {x:d}", x = inout(vreg) x, options(nomem, nostack, pure)); } x }
    pub fn fma(mut x: f64, y: f64, z: f64) -> f64 { unsafe { asm!("fmadd {x:d}, {x:d}, {y:d}, {z:d}", x = inout(vreg) x, y = in(vreg) y, z = in(vreg) z, options(nomem, nostack, pure)); } x }
    pub fn h_to_s(i: u16) -> f32 { let r: f32; unsafe { asm!("fcvt {0:s}, {1:h}", out(vreg) r, in(vreg) i, options(pure, nomem, nostack, preserves_flags)); } r }
    pub fn h_to_d(i: u16) -> f64 { let r: f64; unsafe { asm!("fcvt {0:d}, {1:h}", out(vreg) r, in(vreg) i, options(pure, nomem, nostack, preserves_flags)); } r }
    pub fn s_to_h(i: f32) -> u16 { let r: u16; unsafe { asm!("fcvt {0:h}, {1:s}", out(vreg) r, in(vreg) i, options(pure, nomem, nostack, preserves_flags)); } r }
    pub fn d_to_h(i: f64) -> u16 { let r: u16; unsafe { asm!("fcvt {0:h}, {1:d}", out(vreg) r, in(vreg) i, options(pure, nomem, nostack, preserves_flags)); } r }
    pub fn four(v: [f64; 4]) -> ([u16; 4], [f64; 4]) {
        unsafe {
            let (a, b): (float64x2_t, float64x2_t) = std::mem::transmute(v);
            let h: uint16x4_t;
            asm!("fcvtn {1:v}.2s, {2:v}.2d", "fcvtn2 {1:v}.4s, {3:v}.2d", "fcvtn {0:v}.4h, {1:v}.4s", lateout(vreg) h, out(vreg) _, in(vreg) a, in(vreg) b, options(pure, nomem, nostack));
            let (lo, hi): (float64x2_t, float64x2_t);
            asm!("fcvtl {2:v}.4s, {3:v}.4h", "fcvtl {0:v}.2d, {2:v}.2s", "fcvtl2 {1:v}.2d, {2:v}.4s", lateout(vreg) lo, lateout(vreg) hi, out(vreg) _, in(vreg) h, options(pure, nomem, nostack));
            (std::mem::transmute(h), std::mem::transmute((lo, hi)))
        }
    }
}
#[cfg(target_arch = "aarch64")]
fn main() {
    use inst::*;
    println!("{} {} {} {}", sqrt(2.0), sqrtf(2.0), rint(2.5), fma(0.1, 10.0, -1.0));
    println!("{} {}", add_s(0.1, 0.2), div_d(1.0, 3.0));
    let halves = [0u16, 1, 0x8000, 0x03ff, 0x0400, 0x3c00, 0x3555, 0xc248, 0x7bff, 0x7c00, 0xfc00, 0x7e00, 0x7d23, 0xfe01, 0x0201];
    for a in halves {
        println!("{:x} {:x} {:x} {:x}", h_to_s(a).to_bits(), h_to_d(a).to_bits(), s_to_h(h_to_s(a)), d_to_h(h_to_d(a)));
        let row: Vec<String> = halves.iter().map(|&b| format!("{:x}/{:x}/{:x}/{:x}", add_h(a, b), sub_h(a, b), mul_h(a, b), div_h(a, b))).collect();
        println!("{}", row.join(" "));
    }
    let mut seed = 1u64;
    let mut sum = 0u64;
    for _ in 0..300 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let (a, b) = ((seed >> 20) as u16, (seed >> 40) as u16);
        let f = f32::from_bits(((seed >> 32) as u32 & 0x807f_ffff) | (100 + (seed as u32 >> 8) % 45) << 23);
        for r in [add_h(a, b), mul_h(a, b), div_h(a, b), s_to_h(f), d_to_h(f as f64 * 1.0000001)] {
            sum = sum.rotate_left(5) ^ r as u64;
        }
    }
    println!("{sum:x}");
    println!("{:x?} {:?}", four([1.1, -65519.9, 1e-7, 1e9]).0, four([1.1, -65519.9, 1e-7, 1e9]).1);
    for x in [65504.0, 65519.99, 65520.0, 2f64.powi(-25), 2f64.powi(-25) * 1.01, 2f64.powi(-14) * 0.9999, 1.00048828125, 1.00146484375] {
        print!("{:x} ", d_to_h(x));
    }
    println!();
}
#[cfg(not(target_arch = "aarch64"))]
fn main() {}
