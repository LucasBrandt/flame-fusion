//# ppv-lite86 = "0.2"
use ppv_lite86::*;
#[inline(always)]
fn f<M: Machine>(m: M) -> [u32; 4] {
    let a: M::u32x4 = m.vec([1, 2, 3, 0xffff_ffff]);
    let b: M::u32x4 = m.vec([5, 6, 7, 1]);
    let c = (a + b) ^ a;
    c.rotate_each_word_right7().to_lanes()
}
dispatch!(m, Mach, { fn run() -> [u32; 4] { f(m) } });
fn main() {
    println!("{:x?}", run());
}
