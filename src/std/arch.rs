// The instructions of the processor that programs use without asking first whether it has them, one lane
// after another. On aarch64 that is NEON, which every one of them has. What is not here is refused by name
// when it is reached (`modules::is_instruction`).
pub mod aarch64 {
    macro_rules! registers {
        ($($name:ident [$t:ident; $n:literal] $align:literal)*) => { $(
            #[allow(non_camel_case_types)]
            #[derive(Clone, Copy, Debug)]
            #[repr(C, align($align))]
            pub struct $name([$t; $n]);
        )* };
    }

    registers! {
        uint8x16_t [u8; 16] 16 uint16x8_t [u16; 8] 16 uint32x4_t [u32; 4] 16 uint64x2_t [u64; 2] 16
        int8x16_t [i8; 16] 16 int16x8_t [i16; 8] 16 int32x4_t [i32; 4] 16 int64x2_t [i64; 2] 16
        uint8x8_t [u8; 8] 8 uint16x4_t [u16; 4] 8 uint32x2_t [u32; 2] 8 uint64x1_t [u64; 1] 8
        int8x8_t [i8; 8] 8 int16x4_t [i16; 4] 8 int32x2_t [i32; 2] 8 int64x1_t [i64; 1] 8
    }

    // Every lane from the same lane of two others.
    macro_rules! lanes {
        ($($name:ident $r:ident -> $o:ident [$t:ident; $n:literal] |$x:ident, $y:ident| $e:expr;)*) => { $(
            pub fn $name(a: $r, b: $r) -> $o {
                let mut out = [0 as $t; $n];
                let mut i = 0;
                while i < $n {
                    let ($x, $y) = (a.0[i], b.0[i]);
                    out[i] = $e;
                    i += 1;
                }
                $o(out)
            }
        )* };
    }

    macro_rules! integers {
        ($($r:ident [$t:ident; $n:literal] $o:ident [$u:ident] $dup:ident $mov:ident $ld1:ident $st1:ident $get:ident $set:ident
           $add:ident $sub:ident $and:ident $orr:ident $eor:ident $bic:ident $orn:ident
           $ceq:ident $cgt:ident $cge:ident $clt:ident $cle:ident $tst:ident;)*) => { $(
            pub fn $dup(x: $t) -> $r { $r([x; $n]) }
            pub fn $mov(x: $t) -> $r { $r([x; $n]) }
            pub unsafe fn $ld1(p: *const $t) -> $r {
                let mut out = [0 as $t; $n];
                let mut i = 0;
                while i < $n {
                    out[i] = *p.add(i);
                    i += 1;
                }
                $r(out)
            }
            pub unsafe fn $st1(p: *mut $t, x: $r) {
                let mut i = 0;
                while i < $n {
                    *p.add(i) = x.0[i];
                    i += 1;
                }
            }
            pub fn $get(x: $r, lane: i32) -> $t { x.0[lane as usize] }
            pub fn $set(v: $t, x: $r, lane: i32) -> $r {
                let mut out = x.0;
                out[lane as usize] = v;
                $r(out)
            }
            lanes! {
                $add $r -> $r [$t; $n] |x, y| x.wrapping_add(y);
                $sub $r -> $r [$t; $n] |x, y| x.wrapping_sub(y);
                $and $r -> $r [$t; $n] |x, y| x & y;
                $orr $r -> $r [$t; $n] |x, y| x | y;
                $eor $r -> $r [$t; $n] |x, y| x ^ y;
                $bic $r -> $r [$t; $n] |x, y| x & !y;
                $orn $r -> $r [$t; $n] |x, y| x | !y;
                $ceq $r -> $o [$u; $n] |x, y| if x == y { $u::MAX } else { 0 };
                $cgt $r -> $o [$u; $n] |x, y| if x > y { $u::MAX } else { 0 };
                $cge $r -> $o [$u; $n] |x, y| if x >= y { $u::MAX } else { 0 };
                $clt $r -> $o [$u; $n] |x, y| if x < y { $u::MAX } else { 0 };
                $cle $r -> $o [$u; $n] |x, y| if x <= y { $u::MAX } else { 0 };
                $tst $r -> $o [$u; $n] |x, y| if x & y != 0 { $u::MAX } else { 0 };
            }
        )* };
    }

    integers! {
        uint8x16_t [u8; 16] uint8x16_t [u8] vdupq_n_u8 vmovq_n_u8 vld1q_u8 vst1q_u8 vgetq_lane_u8 vsetq_lane_u8 vaddq_u8 vsubq_u8 vandq_u8 vorrq_u8 veorq_u8 vbicq_u8 vornq_u8 vceqq_u8 vcgtq_u8 vcgeq_u8 vcltq_u8 vcleq_u8 vtstq_u8;
        uint16x8_t [u16; 8] uint16x8_t [u16] vdupq_n_u16 vmovq_n_u16 vld1q_u16 vst1q_u16 vgetq_lane_u16 vsetq_lane_u16 vaddq_u16 vsubq_u16 vandq_u16 vorrq_u16 veorq_u16 vbicq_u16 vornq_u16 vceqq_u16 vcgtq_u16 vcgeq_u16 vcltq_u16 vcleq_u16 vtstq_u16;
        uint32x4_t [u32; 4] uint32x4_t [u32] vdupq_n_u32 vmovq_n_u32 vld1q_u32 vst1q_u32 vgetq_lane_u32 vsetq_lane_u32 vaddq_u32 vsubq_u32 vandq_u32 vorrq_u32 veorq_u32 vbicq_u32 vornq_u32 vceqq_u32 vcgtq_u32 vcgeq_u32 vcltq_u32 vcleq_u32 vtstq_u32;
        uint64x2_t [u64; 2] uint64x2_t [u64] vdupq_n_u64 vmovq_n_u64 vld1q_u64 vst1q_u64 vgetq_lane_u64 vsetq_lane_u64 vaddq_u64 vsubq_u64 vandq_u64 vorrq_u64 veorq_u64 vbicq_u64 vornq_u64 vceqq_u64 vcgtq_u64 vcgeq_u64 vcltq_u64 vcleq_u64 vtstq_u64;
        int8x16_t [i8; 16] uint8x16_t [u8] vdupq_n_s8 vmovq_n_s8 vld1q_s8 vst1q_s8 vgetq_lane_s8 vsetq_lane_s8 vaddq_s8 vsubq_s8 vandq_s8 vorrq_s8 veorq_s8 vbicq_s8 vornq_s8 vceqq_s8 vcgtq_s8 vcgeq_s8 vcltq_s8 vcleq_s8 vtstq_s8;
        uint8x8_t [u8; 8] uint8x8_t [u8] vdup_n_u8 vmov_n_u8 vld1_u8 vst1_u8 vget_lane_u8 vset_lane_u8 vadd_u8 vsub_u8 vand_u8 vorr_u8 veor_u8 vbic_u8 vorn_u8 vceq_u8 vcgt_u8 vcge_u8 vclt_u8 vcle_u8 vtst_u8;
        uint16x4_t [u16; 4] uint16x4_t [u16] vdup_n_u16 vmov_n_u16 vld1_u16 vst1_u16 vget_lane_u16 vset_lane_u16 vadd_u16 vsub_u16 vand_u16 vorr_u16 veor_u16 vbic_u16 vorn_u16 vceq_u16 vcgt_u16 vcge_u16 vclt_u16 vcle_u16 vtst_u16;
        uint32x2_t [u32; 2] uint32x2_t [u32] vdup_n_u32 vmov_n_u32 vld1_u32 vst1_u32 vget_lane_u32 vset_lane_u32 vadd_u32 vsub_u32 vand_u32 vorr_u32 veor_u32 vbic_u32 vorn_u32 vceq_u32 vcgt_u32 vcge_u32 vclt_u32 vcle_u32 vtst_u32;
        uint64x1_t [u64; 1] uint64x1_t [u64] vdup_n_u64 vmov_n_u64 vld1_u64 vst1_u64 vget_lane_u64 vset_lane_u64 vadd_u64 vsub_u64 vand_u64 vorr_u64 veor_u64 vbic_u64 vorn_u64 vceq_u64 vcgt_u64 vcge_u64 vclt_u64 vcle_u64 vtst_u64;
        int8x8_t [i8; 8] uint8x8_t [u8] vdup_n_s8 vmov_n_s8 vld1_s8 vst1_s8 vget_lane_s8 vset_lane_s8 vadd_s8 vsub_s8 vand_s8 vorr_s8 veor_s8 vbic_s8 vorn_s8 vceq_s8 vcgt_s8 vcge_s8 vclt_s8 vcle_s8 vtst_s8;
    }

    lanes! {
        vmaxq_u8 uint8x16_t -> uint8x16_t [u8; 16] |x, y| if x > y { x } else { y };
        vminq_u8 uint8x16_t -> uint8x16_t [u8; 16] |x, y| if x < y { x } else { y };
        vqsubq_u8 uint8x16_t -> uint8x16_t [u8; 16] |x, y| x.saturating_sub(y);
        vqaddq_u8 uint8x16_t -> uint8x16_t [u8; 16] |x, y| x.saturating_add(y);
        vmax_u8 uint8x8_t -> uint8x8_t [u8; 8] |x, y| if x > y { x } else { y };
        vmin_u8 uint8x8_t -> uint8x8_t [u8; 8] |x, y| if x < y { x } else { y };
    }

    pub fn vmvnq_u8(x: uint8x16_t) -> uint8x16_t { veorq_u8(x, vdupq_n_u8(255)) }
    pub fn vmvn_u8(x: uint8x8_t) -> uint8x8_t { veor_u8(x, vdup_n_u8(255)) }

    // Their number is a const parameter there, which rustc also lets callers write as the last argument.
    macro_rules! shifts {
        ($($shr:ident $shl:ident $r:ident [$t:ident; $n:literal];)*) => { $(
            pub fn $shr(x: $r, by: i32) -> $r {
                let mut out = x.0;
                let mut i = 0;
                while i < $n {
                    out[i] = if by as u32 >= $t::BITS { 0 } else { out[i] >> by };
                    i += 1;
                }
                $r(out)
            }
            pub fn $shl(x: $r, by: i32) -> $r {
                let mut out = x.0;
                let mut i = 0;
                while i < $n {
                    out[i] = out[i] << by;
                    i += 1;
                }
                $r(out)
            }
        )* };
    }

    shifts! {
        vshrq_n_u8 vshlq_n_u8 uint8x16_t [u8; 16];
        vshrq_n_u16 vshlq_n_u16 uint16x8_t [u16; 8];
        vshrq_n_u32 vshlq_n_u32 uint32x4_t [u32; 4];
        vshrq_n_u64 vshlq_n_u64 uint64x2_t [u64; 2];
        vshr_n_u8 vshl_n_u8 uint8x8_t [u8; 8];
    }

    // Shifted right, and the lower half kept.
    pub fn vshrn_n_u16(x: uint16x8_t, by: i32) -> uint8x8_t {
        let mut out = [0; 8];
        let mut i = 0;
        while i < 8 {
            out[i] = (x.0[i] >> by) as u8;
            i += 1;
        }
        uint8x8_t(out)
    }
    pub fn vmovn_u16(x: uint16x8_t) -> uint8x8_t { vshrn_n_u16(x, 0) }

    macro_rules! across {
        ($($add:ident $max:ident $min:ident $r:ident $t:ident;)*) => { $(
            pub fn $add(x: $r) -> $t { x.0.iter().fold(0, |a, b| a.wrapping_add(*b)) }
            pub fn $max(x: $r) -> $t { *x.0.iter().max().unwrap() }
            pub fn $min(x: $r) -> $t { *x.0.iter().min().unwrap() }
        )* };
    }

    across! {
        vaddvq_u8 vmaxvq_u8 vminvq_u8 uint8x16_t u8;
        vaddvq_u16 vmaxvq_u16 vminvq_u16 uint16x8_t u16;
        vaddvq_u32 vmaxvq_u32 vminvq_u32 uint32x4_t u32;
        vaddv_u8 vmaxv_u8 vminv_u8 uint8x8_t u8;
    }

    // Sums of neighbours, first those of `a`, then those of `b`.
    pub fn vpaddq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
        let mut out = [0; 16];
        let mut i = 0;
        while i < 8 {
            out[i] = a.0[2 * i].wrapping_add(a.0[2 * i + 1]);
            out[i + 8] = b.0[2 * i].wrapping_add(b.0[2 * i + 1]);
            i += 1;
        }
        uint8x16_t(out)
    }

    pub fn vqtbl1q_u8(table: uint8x16_t, at: uint8x16_t) -> uint8x16_t {
        let mut out = [0; 16];
        let mut i = 0;
        while i < 16 {
            if at.0[i] < 16 {
                out[i] = table.0[at.0[i] as usize];
            }
            i += 1;
        }
        uint8x16_t(out)
    }

    // From lane n of `a` on, and on into `b`.
    pub fn vextq_u8(a: uint8x16_t, b: uint8x16_t, n: i32) -> uint8x16_t {
        let mut out = [0; 16];
        let mut i = 0;
        while i < 16 {
            let k = i + n as usize;
            out[i] = if k < 16 { a.0[k] } else { b.0[k - 16] };
            i += 1;
        }
        uint8x16_t(out)
    }

    pub fn vcntq_u8(x: uint8x16_t) -> uint8x16_t {
        let mut out = x.0;
        let mut i = 0;
        while i < 16 {
            out[i] = out[i].count_ones() as u8;
            i += 1;
        }
        uint8x16_t(out)
    }

    pub fn vget_low_u8(x: uint8x16_t) -> uint8x8_t {
        uint8x8_t([x.0[0], x.0[1], x.0[2], x.0[3], x.0[4], x.0[5], x.0[6], x.0[7]])
    }
    pub fn vget_high_u8(x: uint8x16_t) -> uint8x8_t {
        uint8x8_t([x.0[8], x.0[9], x.0[10], x.0[11], x.0[12], x.0[13], x.0[14], x.0[15]])
    }
    pub fn vcombine_u8(low: uint8x8_t, high: uint8x8_t) -> uint8x16_t {
        let mut out = [0; 16];
        out[..8].copy_from_slice(&low.0);
        out[8..].copy_from_slice(&high.0);
        uint8x16_t(out)
    }

    // Checksums: the polynomial of zip and Ethernet, and Castagnoli's.
    const fn sums(polynomial: u32) -> [u32; 256] {
        let mut out = [0; 256];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut bit = 0;
            while bit < 8 {
                c = if c & 1 == 1 { c >> 1 ^ polynomial } else { c >> 1 };
                bit += 1;
            }
            out[i] = c;
            i += 1;
        }
        out
    }
    const ZIP: [u32; 256] = sums(0xEDB88320);
    const CASTAGNOLI: [u32; 256] = sums(0x82F63B78);
    macro_rules! sum {
        ($($name:ident $table:ident $t:ident;)*) => { $(
            pub fn $name(crc: u32, data: $t) -> u32 {
                let mut c = crc;
                for b in data.to_le_bytes() {
                    c = c >> 8 ^ $table[(c as u8 ^ b) as usize];
                }
                c
            }
        )* };
    }
    sum! {
        __crc32b ZIP u8; __crc32h ZIP u16; __crc32w ZIP u32; __crc32d ZIP u64;
        __crc32cb CASTAGNOLI u8; __crc32ch CASTAGNOLI u16; __crc32cw CASTAGNOLI u32; __crc32cd CASTAGNOLI u64;
    }

    // Products without carries.
    #[allow(non_camel_case_types)]
    pub type p64 = u64;
    #[allow(non_camel_case_types)]
    pub type p128 = u128;
    #[allow(non_camel_case_types)]
    #[derive(Clone, Copy, Debug)]
    #[repr(C, align(16))]
    pub struct poly64x2_t([u64; 2]);
    pub fn vmull_p64(a: p64, b: p64) -> p128 {
        let mut out = 0;
        let mut i = 0;
        while i < 64 {
            if b >> i & 1 == 1 {
                out ^= (a as u128) << i;
            }
            i += 1;
        }
        out
    }
    pub fn vmull_high_p64(a: poly64x2_t, b: poly64x2_t) -> p128 { vmull_p64(a.0[1], b.0[1]) }
    pub fn vgetq_lane_p64(x: poly64x2_t, lane: i32) -> p64 { x.0[lane as usize] }
    pub fn vreinterpretq_p64_u64(x: uint64x2_t) -> poly64x2_t { poly64x2_t(x.0) }
    pub fn vreinterpretq_u64_p64(x: poly64x2_t) -> uint64x2_t { uint64x2_t(x.0) }
    pub fn vreinterpretq_u64_p128(x: p128) -> uint64x2_t { uint64x2_t([x as u64, (x >> 64) as u64]) }
    pub fn vreinterpretq_p128_u64(x: uint64x2_t) -> p128 { x.0[0] as u128 | (x.0[1] as u128) << 64 }

    // The same bits as other lanes. The first is the lowest, as the memory of these machines has it.
    macro_rules! views {
        ($($name:ident $from:ident -> $to:ident [$t:ident; $n:literal];)*) => { $(
            pub fn $name(x: $from) -> $to {
                let mut bytes = [0u8; $n * ($t::BITS as usize / 8)];
                let mut at = 0;
                for lane in x.0 {
                    for b in lane.to_le_bytes() {
                        bytes[at] = b;
                        at += 1;
                    }
                }
                let mut out = [0 as $t; $n];
                let each = $t::BITS as usize / 8;
                let mut i = 0;
                while i < $n {
                    out[i] = $t::from_le_bytes(bytes[i * each..(i + 1) * each].try_into().unwrap());
                    i += 1;
                }
                $to(out)
            }
        )* };
    }

    views! {
        vreinterpretq_u16_u8 uint8x16_t -> uint16x8_t [u16; 8]; vreinterpretq_u32_u8 uint8x16_t -> uint32x4_t [u32; 4];
        vreinterpretq_u64_u8 uint8x16_t -> uint64x2_t [u64; 2]; vreinterpretq_s8_u8 uint8x16_t -> int8x16_t [i8; 16];
        vreinterpretq_u8_u16 uint16x8_t -> uint8x16_t [u8; 16]; vreinterpretq_u64_u16 uint16x8_t -> uint64x2_t [u64; 2];
        vreinterpretq_u8_u32 uint32x4_t -> uint8x16_t [u8; 16]; vreinterpretq_u64_u32 uint32x4_t -> uint64x2_t [u64; 2];
        vreinterpretq_u8_u64 uint64x2_t -> uint8x16_t [u8; 16]; vreinterpretq_u32_u64 uint64x2_t -> uint32x4_t [u32; 4];
        vreinterpretq_u8_s8 int8x16_t -> uint8x16_t [u8; 16];
        vreinterpret_u64_u8 uint8x8_t -> uint64x1_t [u64; 1]; vreinterpret_u8_u64 uint64x1_t -> uint8x8_t [u8; 8];
        vreinterpret_u16_u8 uint8x8_t -> uint16x4_t [u16; 4]; vreinterpret_u32_u8 uint8x8_t -> uint32x2_t [u32; 2];
        vreinterpret_s8_u8 uint8x8_t -> int8x8_t [i8; 8]; vreinterpret_u8_s8 int8x8_t -> uint8x8_t [u8; 8];
    }
}
