#[cfg(target_arch = "aarch64")]
mod v {
    use core::arch::aarch64::*;
    pub fn has() -> bool { cfg!(target_feature = "neon") && std::env::args().count() > 100 }
    #[derive(Clone, Copy)] pub struct F(uint8x16_t);
    impl F { pub unsafe fn new(b: u8) -> F { F(vdupq_n_u8(b)) } pub unsafe fn mask(self) -> u64 { let a = vreinterpretq_u16_u8(self.0); let m = vshrn_n_u16(a, 4); vget_lane_u64(vreinterpret_u64_u8(m), 0) } }
    pub fn find(h: &[u8], b: u8) -> Option<u64> { if !has() { return None; } unsafe { Some(F::new(b).mask() + h.len() as u64) } }
}
#[cfg(target_arch = "x86_64")]
mod v {
    use core::arch::x86_64::*;
    pub fn has() -> bool { is_x86_feature_detected!("avx2") && std::env::args().count() > 100 }
    #[target_feature(enable = "avx2")] unsafe fn go(b: u8) -> i32 { let v = _mm256_set1_epi8(b as i8); _mm256_movemask_epi8(v) }
    pub fn find(h: &[u8], b: u8) -> Option<u64> { if !has() { return None; } Some(unsafe { go(b) } as u64 + h.len() as u64) }
}
fn main() { println!("{:?} {}", v::find(b"abc", b'c'), b"abc".iter().position(|b| *b == b'c').unwrap()); }
