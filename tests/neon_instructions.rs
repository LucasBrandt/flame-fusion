// Instructions of the processor that need no asking.
#[cfg(target_arch = "aarch64")]
mod v {
    use core::arch::aarch64::*;
    pub unsafe fn all() {
        let a = [1u8, 2, 3, 200, 5, 60, 7, 8, 9, 10, 11, 12, 13, 14, 15, 255]; let x = vld1q_u8(a.as_ptr()); let y = vdupq_n_u8(9);
        let show = |v: uint8x16_t| { let mut o = [0u8; 16]; vst1q_u8(o.as_mut_ptr(), v); println!("{:?}", o); };
        show(x); show(vandq_u8(x, y)); show(vceqq_u8(x, y)); show(vcleq_u8(x, y)); show(vcgtq_u8(x, y)); show(vmvnq_u8(x)); show(vbicq_u8(x, y)); show(vornq_u8(x, y)); show(veorq_u8(x, y)); show(vaddq_u8(x, x)); show(vsubq_u8(y, x)); show(vmaxq_u8(x, y)); show(vminq_u8(x, y)); show(vqsubq_u8(x, y)); show(vtstq_u8(x, y));
        show(vshrq_n_u8(x, 4)); show(vshrq_n_u8::<4>(x)); show(vshlq_n_u8::<3>(x)); show(vqtbl1q_u8(x, vandq_u8(x, vdupq_n_u8(0x8f)))); show(vextq_u8::<5>(x, y)); show(vcntq_u8(x)); show(vpaddq_u8(x, y)); show(vcombine_u8(vget_high_u8(x), vget_low_u8(x)));
        let m = vreinterpretq_u64_u8(x); println!("{} {}", vgetq_lane_u64(m, 0), vgetq_lane_u64::<1>(m)); let n = vshrn_n_u16::<4>(vreinterpretq_u16_u8(vceqq_u8(x, y))); println!("{:x}", vget_lane_u64::<0>(vreinterpret_u64_u8(n))); println!("{} {} {}", vmaxvq_u8(x), vminvq_u8(x), vaddvq_u8(x)); println!("{}", std::mem::size_of::<uint8x16_t>());
        let t: [u8; 16] = core::mem::transmute(x); println!("{:?}", t); let z: uint8x16_t = core::mem::transmute([7u8; 16]); show(z);
    }
}
fn main() { unsafe { v::all() } }
