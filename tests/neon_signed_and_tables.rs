#[cfg(target_arch = "aarch64")]
fn main() {
    use std::arch::aarch64::*;
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    unsafe {
        for round in 0..6 {
            let mut m = [0u8; 80];
            for b in &mut m {
                *b = match round { 0 => 0x80, 1 => 0xff, _ => next() as u8 };
            }
            if round == 2 {
                m.iter_mut().skip(64).enumerate().for_each(|(i, b)| *b = (i * 5) as u8);
            }
            let p = m.as_ptr();
            let (a, b) = (vld1_s16(p.cast()), vld1_s16(p.add(8).cast()));
            println!("{:?} {:?} {:?}", a, vqdmulh_s16(a, b), vqdmulh_n_s16(a, i16::MIN));
            println!("{:?} {:?} {:?} {:?}", vadd_s16(a, b), vsub_s16(a, b), vpadd_s16(a, b), vcgt_s16(a, b));
            let (a, b) = (vld1q_s16(p.cast()), vld1q_s16(p.add(16).cast()));
            println!("{:?} {:?} {:?}", vqdmulhq_s16(a, b), vqdmulhq_n_s16(a, 77), vcleq_s16(a, b));
            let (a, b) = (vld1_s32(p.cast()), vld1_s32(p.add(8).cast()));
            println!("{:?} {:?} {:?} {:?}", vqdmulh_s32(a, b), vqdmulh_n_s32(a, -5), vpadd_s32(a, b), vceq_s32(a, a));
            let (a, b) = (vld1q_s32(p.cast()), vld1q_s32(p.add(16).cast()));
            println!("{:?} {:?} {:?} {}", vqdmulhq_s32(a, b), vqdmulhq_n_s32(a, i32::MIN), vcgeq_s32(a, b), vgetq_lane_s32(a, 2));
            println!("{:?}", vpadd_s8(vld1_s8(p.cast()), vld1_s8(p.add(8).cast())));
            println!("{:?} {:?} {:?}", vpaddl_u8(vld1_u8(p)), vpaddl_u16(vld1_u16(p.cast())), vpaddl_u32(vld1_u32(p.cast())));
            let q = |i: usize| vld1q_u8(p.add(16 * i));
            let d = |i: usize| vld1_u8(p.add(8 * i));
            println!("{:?} {:?}", vqtbl2q_u8(uint8x16x2_t(q(0), q(1)), q(4)), vqtbl3q_u8(uint8x16x3_t(q(0), q(1), q(2)), q(4)));
            println!("{:?} {:?}", vqtbl4q_u8(uint8x16x4_t(q(0), q(1), q(2), q(3)), q(4)), uint8x16x2_t(q(0), q(1)));
            println!("{:?} {:?}", vtbl1_u8(d(0), d(8)), vtbl2_u8(uint8x8x2_t(d(0), d(1)), d(8)));
            println!("{:?} {:?}", vtbl3_u8(uint8x8x3_t(d(0), d(1), d(2)), d(8)), vtbl4_u8(uint8x8x4_t(d(0), d(1), d(2), d(3)), d(9)));
            let x = vcombine_p64(vcreate_p64(next()), vcreate_p64(next()));
            println!("{:?} {:?} {}", x, vcreate_p64(7), vgetq_lane_p64(x, 1));
            let mut out = [0i16; 4];
            vst1_s16(out.as_mut_ptr(), vset_lane_s16(-3, vld1_s16(p.cast()), 1));
            println!("{out:?}");
        }
    }
}
#[cfg(not(target_arch = "aarch64"))]
fn main() {}
