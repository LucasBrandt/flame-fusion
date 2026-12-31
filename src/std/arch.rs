// The instructions of the processor that programs use without asking first whether it has them. On aarch64 that is NEON, which every one of them has. What is not here is refused by name
// when it is reached (`modules::is_instruction`).
// A register is one number, with the first lane lowest: most of what is done to its lanes can be done to all of them at
// once. `lanes` and `of` are for the rest.
pub mod aarch64 {
    macro_rules! registers {
        ($($name:ident [$t:ident; $n:literal] $bits:ident $code:literal $join:ident $align:literal)*) => { $(
            #[allow(non_camel_case_types)]
            #[derive(Clone, Copy)]
            #[repr(C, align($align))]
            pub struct $name($bits);
            impl $name {
                // One lane full of ones, a one in each lane, and in each lane its highest bit, or all the others.
                const FULL: $bits = $bits::MAX >> ($bits::BITS - $t::BITS);
                const ONES: $bits = $bits::MAX / $name::FULL;
                const HIGH: $bits = $name::ONES << ($t::BITS - 1);
                const LOW: $bits = $bits::MAX ^ $name::HIGH;
                pub(crate) fn lanes(self) -> [$t; $n] { split(self.0, $code) }
                pub(crate) fn of(x: [$t; $n]) -> $name { $name($join(x, $code)) }
            }
            impl std::fmt::Debug for $name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    let mut out = f.debug_tuple(stringify!($name));
                    for lane in &self.lanes() {
                        out.field(lane);
                    }
                    out.finish()
                }
            }
        )* };
    }

    registers! {
        uint8x16_t [u8; 16] u128 "C16" join 16 uint16x8_t [u16; 8] u128 "S<8" join 16 uint32x4_t [u32; 4] u128 "L<4" join 16 uint64x2_t [u64; 2] u128 "Q<2" join 16
        int8x16_t [i8; 16] u128 "c16" join 16 int16x8_t [i16; 8] u128 "s<8" join 16 int32x4_t [i32; 4] u128 "l<4" join 16 int64x2_t [i64; 2] u128 "q<2" join 16
        uint8x8_t [u8; 8] u64 "C8" join_half 8 uint16x4_t [u16; 4] u64 "S<4" join_half 8 uint32x2_t [u32; 2] u64 "L<2" join_half 8 uint64x1_t [u64; 1] u64 "Q<1" join_half 8
        int8x8_t [i8; 8] u64 "c8" join_half 8 int16x4_t [i16; 4] u64 "s<4" join_half 8 int32x2_t [i32; 2] u64 "l<2" join_half 8 int64x1_t [i64; 1] u64 "q<1" join_half 8
    }

    macro_rules! float_registers {
        ($($name:ident [$t:ident; $n:literal] $align:literal)*) => { $(
            #[allow(non_camel_case_types)]
            #[derive(Clone, Copy)]
            #[repr(C, align($align))]
            pub struct $name([$t; $n]);
            impl std::fmt::Debug for $name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    let mut out = f.debug_tuple(stringify!($name));
                    for lane in &self.0 {
                        out.field(lane);
                    }
                    out.finish()
                }
            }
        )* };
    }
    float_registers! { float32x4_t [f32; 4] 16 float64x2_t [f64; 2] 16 float32x2_t [f32; 2] 8 }

    #[rb("[$1 & 0xffff_ffff_ffff_ffff, $1 >> 64].pack(\"Q<2\").unpack($2)")]
    fn split<B, L>(bits: B, code: &str) -> L;
    #[rb("$1.pack($2).unpack(\"Q<2\").then { |low, high| low | high << 64 }")]
    fn join<L>(lanes: L, code: &str) -> u128;
    #[rb("$1.pack($2).unpack1(\"Q<\")")]
    fn join_half<L>(lanes: L, code: &str) -> u64;
    #[rb("$1.lanes($2, $3)")]
    unsafe fn lanes_at<T, B>(p: *const T, n: usize, code: &str) -> B;
    #[rb("$1.put_lanes($2, $3, $4)")]
    unsafe fn put_lanes<T, B>(p: *mut T, lanes: B, n: usize, code: &str);

    // Sums and differences stay in their lanes if nothing is carried out of the highest bits, which come last.
    #[rb("(($1 & $3) + ($2 & $3)) ^ (($1 ^ $2) & $4)")]
    fn sum<B>(a: B, b: B, low: B, high: B) -> B;
    #[rb("(($1 | $4) - ($2 & $3)) ^ (($1 ^ $2 ^ $4) & $4)")]
    fn difference<B>(a: B, b: B, low: B, high: B) -> B;
    // Here the highest bit says yes or no: is there anything in a lane? Is what is in `a` as large as that in `b`?
    #[rb("((($1 & $2) + $2) | ($1)) & $3")]
    fn anything<B>(x: B, low: B, high: B) -> B;
    #[rb("((($1 | $4) - ($2 & $3)) & ($1 | ($2 ^ $4)) | ($1 & ($2 ^ $4))) & $4")]
    fn as_large<B>(a: B, b: B, low: B, high: B) -> B;
    // And that for all of the lane.
    #[rb("($1 >> ($2 - 1)) * $3")]
    fn all_of_it<B>(high: B, lane: u32, full: B) -> B;
    #[rb("$1 * $2")]
    fn times<B>(x: B, ones: B) -> B;
    #[rb("($1 << $2) & (($3 << $2 & $3) * $4)")]
    fn to_left<B>(x: B, by: i32, full: B, ones: B) -> B;
    #[rb("($1 >> $2) & (($3 >> $2) * $4)")]
    fn to_right<B>(x: B, by: i32, full: B, ones: B) -> B;

    // Every lane from the same lane of two others.
    macro_rules! at_once {
        ($($name:ident $r:ident -> $o:ident |$x:ident, $y:ident| $e:expr;)*) => { $(
            pub fn $name(a: $r, b: $r) -> $o {
                let ($x, $y) = (a.0, b.0);
                $o($e)
            }
        )* };
    }

    // (`$sign` is what makes numbers with a sign compare as those without.)
    macro_rules! integers {
        ($($r:ident [$t:ident; $n:literal] $code:literal $bits:ident $sign:ident $o:ident [$u:ident] $dup:ident $mov:ident $ld1:ident $st1:ident $get:ident $set:ident
           $add:ident $sub:ident $and:ident $orr:ident $eor:ident $bic:ident $orn:ident
           $ceq:ident $cgt:ident $cge:ident $clt:ident $cle:ident $tst:ident;)*) => { $(
            pub fn $dup(x: $t) -> $r { $r(times(x as $u as $bits, $r::ONES)) }
            pub fn $mov(x: $t) -> $r { $dup(x) }
            pub unsafe fn $ld1(p: *const $t) -> $r { $r(lanes_at(p, $n, $code)) }
            pub unsafe fn $st1(p: *mut $t, x: $r) { put_lanes(p, x.0, $n, $code) }
            pub fn $get(x: $r, lane: i32) -> $t { (x.0 >> (lane as u32 * $t::BITS)) as $t }
            pub fn $set(v: $t, x: $r, lane: i32) -> $r {
                let at = lane as u32 * $t::BITS;
                $r(x.0 ^ (x.0 & $r::FULL << at) | (v as $u as $bits) << at)
            }
            at_once! {
                $add $r -> $r |x, y| sum(x, y, $r::LOW, $r::HIGH);
                $sub $r -> $r |x, y| difference(x, y, $r::LOW, $r::HIGH);
                $and $r -> $r |x, y| x & y;
                $orr $r -> $r |x, y| x | y;
                $eor $r -> $r |x, y| x ^ y;
                $bic $r -> $r |x, y| x ^ (x & y);
                $orn $r -> $r |x, y| x | (y ^ $bits::MAX);
                $ceq $r -> $o |x, y| { let z = x ^ y; all_of_it(anything(z, $r::LOW, $r::HIGH) ^ $r::HIGH, $t::BITS, $r::FULL) };
                $cge $r -> $o |x, y| all_of_it(as_large($sign!(x, $r), $sign!(y, $r), $r::LOW, $r::HIGH), $t::BITS, $r::FULL);
                $cgt $r -> $o |x, y| all_of_it(as_large($sign!(y, $r), $sign!(x, $r), $r::LOW, $r::HIGH) ^ $r::HIGH, $t::BITS, $r::FULL);
                $tst $r -> $o |x, y| { let z = x & y; all_of_it(anything(z, $r::LOW, $r::HIGH), $t::BITS, $r::FULL) };
            }
            pub fn $clt(a: $r, b: $r) -> $o { $cgt(b, a) }
            pub fn $cle(a: $r, b: $r) -> $o { $cge(b, a) }
        )* };
    }
    macro_rules! plain { ($x:ident, $r:ident) => { $x }; }
    macro_rules! signed { ($x:ident, $r:ident) => { $x ^ $r::HIGH }; }

    integers! {
        uint8x16_t [u8; 16] "C16" u128 plain uint8x16_t [u8] vdupq_n_u8 vmovq_n_u8 vld1q_u8 vst1q_u8 vgetq_lane_u8 vsetq_lane_u8 vaddq_u8 vsubq_u8 vandq_u8 vorrq_u8 veorq_u8 vbicq_u8 vornq_u8 vceqq_u8 vcgtq_u8 vcgeq_u8 vcltq_u8 vcleq_u8 vtstq_u8;
        uint16x8_t [u16; 8] "S<8" u128 plain uint16x8_t [u16] vdupq_n_u16 vmovq_n_u16 vld1q_u16 vst1q_u16 vgetq_lane_u16 vsetq_lane_u16 vaddq_u16 vsubq_u16 vandq_u16 vorrq_u16 veorq_u16 vbicq_u16 vornq_u16 vceqq_u16 vcgtq_u16 vcgeq_u16 vcltq_u16 vcleq_u16 vtstq_u16;
        uint32x4_t [u32; 4] "L<4" u128 plain uint32x4_t [u32] vdupq_n_u32 vmovq_n_u32 vld1q_u32 vst1q_u32 vgetq_lane_u32 vsetq_lane_u32 vaddq_u32 vsubq_u32 vandq_u32 vorrq_u32 veorq_u32 vbicq_u32 vornq_u32 vceqq_u32 vcgtq_u32 vcgeq_u32 vcltq_u32 vcleq_u32 vtstq_u32;
        uint64x2_t [u64; 2] "Q<2" u128 plain uint64x2_t [u64] vdupq_n_u64 vmovq_n_u64 vld1q_u64 vst1q_u64 vgetq_lane_u64 vsetq_lane_u64 vaddq_u64 vsubq_u64 vandq_u64 vorrq_u64 veorq_u64 vbicq_u64 vornq_u64 vceqq_u64 vcgtq_u64 vcgeq_u64 vcltq_u64 vcleq_u64 vtstq_u64;
        int8x16_t [i8; 16] "c16" u128 signed uint8x16_t [u8] vdupq_n_s8 vmovq_n_s8 vld1q_s8 vst1q_s8 vgetq_lane_s8 vsetq_lane_s8 vaddq_s8 vsubq_s8 vandq_s8 vorrq_s8 veorq_s8 vbicq_s8 vornq_s8 vceqq_s8 vcgtq_s8 vcgeq_s8 vcltq_s8 vcleq_s8 vtstq_s8;
        int16x8_t [i16; 8] "s<8" u128 signed uint16x8_t [u16] vdupq_n_s16 vmovq_n_s16 vld1q_s16 vst1q_s16 vgetq_lane_s16 vsetq_lane_s16 vaddq_s16 vsubq_s16 vandq_s16 vorrq_s16 veorq_s16 vbicq_s16 vornq_s16 vceqq_s16 vcgtq_s16 vcgeq_s16 vcltq_s16 vcleq_s16 vtstq_s16;
        int32x4_t [i32; 4] "l<4" u128 signed uint32x4_t [u32] vdupq_n_s32 vmovq_n_s32 vld1q_s32 vst1q_s32 vgetq_lane_s32 vsetq_lane_s32 vaddq_s32 vsubq_s32 vandq_s32 vorrq_s32 veorq_s32 vbicq_s32 vornq_s32 vceqq_s32 vcgtq_s32 vcgeq_s32 vcltq_s32 vcleq_s32 vtstq_s32;
        uint8x8_t [u8; 8] "C8" u64 plain uint8x8_t [u8] vdup_n_u8 vmov_n_u8 vld1_u8 vst1_u8 vget_lane_u8 vset_lane_u8 vadd_u8 vsub_u8 vand_u8 vorr_u8 veor_u8 vbic_u8 vorn_u8 vceq_u8 vcgt_u8 vcge_u8 vclt_u8 vcle_u8 vtst_u8;
        uint16x4_t [u16; 4] "S<4" u64 plain uint16x4_t [u16] vdup_n_u16 vmov_n_u16 vld1_u16 vst1_u16 vget_lane_u16 vset_lane_u16 vadd_u16 vsub_u16 vand_u16 vorr_u16 veor_u16 vbic_u16 vorn_u16 vceq_u16 vcgt_u16 vcge_u16 vclt_u16 vcle_u16 vtst_u16;
        uint32x2_t [u32; 2] "L<2" u64 plain uint32x2_t [u32] vdup_n_u32 vmov_n_u32 vld1_u32 vst1_u32 vget_lane_u32 vset_lane_u32 vadd_u32 vsub_u32 vand_u32 vorr_u32 veor_u32 vbic_u32 vorn_u32 vceq_u32 vcgt_u32 vcge_u32 vclt_u32 vcle_u32 vtst_u32;
        uint64x1_t [u64; 1] "Q<1" u64 plain uint64x1_t [u64] vdup_n_u64 vmov_n_u64 vld1_u64 vst1_u64 vget_lane_u64 vset_lane_u64 vadd_u64 vsub_u64 vand_u64 vorr_u64 veor_u64 vbic_u64 vorn_u64 vceq_u64 vcgt_u64 vcge_u64 vclt_u64 vcle_u64 vtst_u64;
        int8x8_t [i8; 8] "c8" u64 signed uint8x8_t [u8] vdup_n_s8 vmov_n_s8 vld1_s8 vst1_s8 vget_lane_s8 vset_lane_s8 vadd_s8 vsub_s8 vand_s8 vorr_s8 veor_s8 vbic_s8 vorn_s8 vceq_s8 vcgt_s8 vcge_s8 vclt_s8 vcle_s8 vtst_s8;
        int16x4_t [i16; 4] "s<4" u64 signed uint16x4_t [u16] vdup_n_s16 vmov_n_s16 vld1_s16 vst1_s16 vget_lane_s16 vset_lane_s16 vadd_s16 vsub_s16 vand_s16 vorr_s16 veor_s16 vbic_s16 vorn_s16 vceq_s16 vcgt_s16 vcge_s16 vclt_s16 vcle_s16 vtst_s16;
        int32x2_t [i32; 2] "l<2" u64 signed uint32x2_t [u32] vdup_n_s32 vmov_n_s32 vld1_s32 vst1_s32 vget_lane_s32 vset_lane_s32 vadd_s32 vsub_s32 vand_s32 vorr_s32 veor_s32 vbic_s32 vorn_s32 vceq_s32 vcgt_s32 vcge_s32 vclt_s32 vcle_s32 vtst_s32;
    }

    // The larger ones, wherever they are.
    macro_rules! chosen {
        ($($max:ident $min:ident $cge:ident $r:ident;)*) => { $(
            pub fn $max(a: $r, b: $r) -> $r { $r(b.0 ^ ((a.0 ^ b.0) & $cge(a, b).0)) }
            pub fn $min(a: $r, b: $r) -> $r { $r(a.0 ^ ((a.0 ^ b.0) & $cge(a, b).0)) }
        )* };
    }
    chosen! { vmaxq_u8 vminq_u8 vcgeq_u8 uint8x16_t; vmax_u8 vmin_u8 vcge_u8 uint8x8_t; }
    pub fn vqsubq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t { vsubq_u8(vmaxq_u8(a, b), b) }
    pub fn vqaddq_u8(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t { vaddq_u8(vminq_u8(a, vmvnq_u8(b)), b) }

    pub fn vmvnq_u8(x: uint8x16_t) -> uint8x16_t { uint8x16_t(x.0 ^ u128::MAX) }
    pub fn vmvn_u8(x: uint8x8_t) -> uint8x8_t { uint8x8_t(x.0 ^ u64::MAX) }

    // Their number is a const parameter there, which rustc also lets callers write as the last argument.
    macro_rules! shifts {
        ($($shr:ident $shl:ident $r:ident;)*) => { $(
            pub fn $shr(x: $r, by: i32) -> $r { $r(to_right(x.0, by, $r::FULL, $r::ONES)) }
            pub fn $shl(x: $r, by: i32) -> $r { $r(to_left(x.0, by, $r::FULL, $r::ONES)) }
        )* };
    }

    shifts! {
        vshrq_n_u8 vshlq_n_u8 uint8x16_t;
        vshrq_n_u16 vshlq_n_u16 uint16x8_t;
        vshrq_n_u32 vshlq_n_u32 uint32x4_t;
        vshrq_n_u64 vshlq_n_u64 uint64x2_t;
        vshr_n_u8 vshl_n_u8 uint8x8_t;
    }

    // Shifted right, and the lower half kept.
    pub fn vshrn_n_u16(x: uint16x8_t, by: i32) -> uint8x8_t {
        let one = (x.0 >> by) & 0x00ff_00ff_00ff_00ff_00ff_00ff_00ff_00ff;
        let two = (one | one >> 8) & 0x0000_ffff_0000_ffff_0000_ffff_0000_ffff;
        let four = (two | two >> 16) & 0x0000_0000_ffff_ffff_0000_0000_ffff_ffff;
        uint8x8_t((four | four >> 32) as u64)
    }
    pub fn vmovn_u16(x: uint16x8_t) -> uint8x8_t { vshrn_n_u16(x, 0) }

    macro_rules! across {
        ($($add:ident $max:ident $min:ident $r:ident $t:ident;)*) => { $(
            pub fn $add(x: $r) -> $t { x.lanes().iter().fold(0, |a, b| a.wrapping_add(*b)) }
            pub fn $max(x: $r) -> $t { *x.lanes().iter().max().unwrap() }
            pub fn $min(x: $r) -> $t { *x.lanes().iter().min().unwrap() }
        )* };
    }

    across! {
        vaddvq_u8 vmaxvq_u8 vminvq_u8 uint8x16_t u8;
        vaddvq_u16 vmaxvq_u16 vminvq_u16 uint16x8_t u16;
        vaddvq_u32 vmaxvq_u32 vminvq_u32 uint32x4_t u32;
        vaddv_u8 vmaxv_u8 vminv_u8 uint8x8_t u8;
    }

    // Of neighbours, first those of `a`, then those of `b`.
    macro_rules! neighbours {
        ($($name:ident $r:ident [$t:ident; $n:literal] |$x:ident, $y:ident| $e:expr;)*) => { $(
            pub fn $name(a: $r, b: $r) -> $r {
                let (a, b) = (a.lanes(), b.lanes());
                let mut out = [0 as $t; $n];
                let mut i = 0;
                while i < $n {
                    let from = if i < $n / 2 { &a } else { &b };
                    let ($x, $y) = (from[2 * i % $n], from[2 * i % $n + 1]);
                    out[i] = $e;
                    i += 1;
                }
                $r::of(out)
            }
        )* };
    }

    neighbours! {
        vpaddq_u8 uint8x16_t [u8; 16] |x, y| x.wrapping_add(y);
        vpmaxq_u8 uint8x16_t [u8; 16] |x, y| if x > y { x } else { y };
        vpminq_u8 uint8x16_t [u8; 16] |x, y| if x < y { x } else { y };
        vpaddq_u32 uint32x4_t [u32; 4] |x, y| x.wrapping_add(y);
        vpmaxq_u32 uint32x4_t [u32; 4] |x, y| if x > y { x } else { y };
        vpadd_u8 uint8x8_t [u8; 8] |x, y| x.wrapping_add(y);
        vpadd_u16 uint16x4_t [u16; 4] |x, y| x.wrapping_add(y);
        vpadd_u32 uint32x2_t [u32; 2] |x, y| x.wrapping_add(y);
        vpadd_s8 int8x8_t [i8; 8] |x, y| x.wrapping_add(y);
        vpadd_s16 int16x4_t [i16; 4] |x, y| x.wrapping_add(y);
        vpadd_s32 int32x2_t [i32; 2] |x, y| x.wrapping_add(y);
        vpmax_u8 uint8x8_t [u8; 8] |x, y| if x > y { x } else { y };
        vpmin_u8 uint8x8_t [u8; 8] |x, y| if x < y { x } else { y };
        vuzp1q_u8 uint8x16_t [u8; 16] |x, _y| x;
        vuzp2q_u8 uint8x16_t [u8; 16] |_x, y| y;
    }

    // The lanes in another order, turned around in groups of `$k`.
    macro_rules! turned {
        ($($name:ident $r:ident [$n:literal] $k:literal;)*) => { $(
            pub fn $name(x: $r) -> $r {
                let x = x.lanes();
                let mut out = x;
                let mut i = 0;
                while i < $n {
                    out[i] = x[i / $k * $k + $k - 1 - i % $k];
                    i += 1;
                }
                $r::of(out)
            }
        )* };
    }

    turned! {
        vrev32q_u8 uint8x16_t [16] 4; vrev64q_u8 uint8x16_t [16] 8;
        vrev32_u8 uint8x8_t [8] 4; vrev64_u8 uint8x8_t [8] 8;
        vrev64q_u16 uint16x8_t [8] 4;
    }

    // Neighbours swapped.
    macro_rules! swapped {
        ($($name:ident $r:ident $bits:ident [$t:ident];)*) => { $(
            pub fn $name(x: $r) -> $r {
                let first = $bits::MAX / ($r::FULL + 2);
                $r((x.0 >> $t::BITS) & first | (x.0 & first) << $t::BITS)
            }
        )* };
    }

    swapped! {
        vrev16q_u8 uint8x16_t u128 [u8]; vrev16_u8 uint8x8_t u64 [u8];
        vrev32q_u16 uint16x8_t u128 [u16]; vrev64q_u32 uint32x4_t u128 [u32];
    }

    pub fn vcgez_s8(x: int8x8_t) -> uint8x8_t { vcge_s8(x, vdup_n_s8(0)) }
    pub fn vcltz_s8(x: int8x8_t) -> uint8x8_t { vclt_s8(x, vdup_n_s8(0)) }
    pub fn vcgezq_s8(x: int8x16_t) -> uint8x16_t { vcgeq_s8(x, vdupq_n_s8(0)) }
    pub fn vcltzq_s8(x: int8x16_t) -> uint8x16_t { vcltq_s8(x, vdupq_n_s8(0)) }

    pub fn vqtbl1q_u8(table: uint8x16_t, at: uint8x16_t) -> uint8x16_t { uint8x16_t::of(looked_up(table.lanes(), at.lanes())) }
    #[rb("$2.map { |i| $1[i] || 0 }")]
    fn looked_up(table: [u8; 16], at: [u8; 16]) -> [u8; 16];

    macro_rules! tables {
        ($($r:ident: $one:ident; $($name:ident $table:ident ($($i:tt)+);)*)*) => { $($(
            #[allow(non_camel_case_types)]
            #[derive(Clone, Copy, Debug)]
            #[repr(C)]
            pub struct $table($(pub tables!(@ $i $r)),+);
            pub fn $name(table: $table, at: $one) -> $one { $one::of(looked_up_in([$(table.$i.lanes()),+], at.lanes())) }
        )*)* };
        (@ $i:tt $r:ident) => { $r };
    }
    tables! {
        uint8x16_t: uint8x16_t; vqtbl2q_u8 uint8x16x2_t (0 1); vqtbl3q_u8 uint8x16x3_t (0 1 2); vqtbl4q_u8 uint8x16x4_t (0 1 2 3);
        uint8x8_t: uint8x8_t; vtbl2_u8 uint8x8x2_t (0 1); vtbl3_u8 uint8x8x3_t (0 1 2); vtbl4_u8 uint8x8x4_t (0 1 2 3);
    }
    pub fn vtbl1_u8(table: uint8x8_t, at: uint8x8_t) -> uint8x8_t { uint8x8_t::of(looked_up_in([table.lanes()], at.lanes())) }
    #[rb("$1.flatten.then { |all| $2.map { |i| all[i] || 0 } }")]
    fn looked_up_in<T, L>(tables: T, at: L) -> L;

    // The upper halves of products, doubled. Only the lowest number squared does not fit.
    macro_rules! doubled {
        ($($name:ident $by:ident $dup:ident $r:ident [$t:ident; $n:literal] $wide:ident;)*) => { $(
            pub fn $name(a: $r, b: $r) -> $r {
                let (mut out, b) = (a.lanes(), b.lanes());
                let mut i = 0;
                while i < $n {
                    out[i] = (out[i] as $wide * b[i] as $wide >> ($t::BITS - 1)).min($t::MAX as $wide) as $t;
                    i += 1;
                }
                $r::of(out)
            }
            pub fn $by(a: $r, b: $t) -> $r { $name(a, $dup(b)) }
        )* };
    }
    doubled! {
        vqdmulh_s16 vqdmulh_n_s16 vdup_n_s16 int16x4_t [i16; 4] i32; vqdmulhq_s16 vqdmulhq_n_s16 vdupq_n_s16 int16x8_t [i16; 8] i32;
        vqdmulh_s32 vqdmulh_n_s32 vdup_n_s32 int32x2_t [i32; 2] i64; vqdmulhq_s32 vqdmulhq_n_s32 vdupq_n_s32 int32x4_t [i32; 4] i64;
    }

    // From lane n of `a` on, and on into `b`.
    #[rb("($1 >> $3) | (($2 << ($4 - $3)) & $5)")]
    fn from_both<B>(a: B, b: B, by: u32, of: u32, all: B) -> B;
    macro_rules! ext {
        ($($name:ident $r:ident [$t:ident] $bits:ident;)*) => { $(
            pub fn $name(a: $r, b: $r, n: i32) -> $r { $r(from_both(a.0, b.0, n as u32 * $t::BITS, $bits::BITS, $bits::MAX)) }
        )* };
    }

    ext! {
        vextq_u8 uint8x16_t [u8] u128; vextq_u16 uint16x8_t [u16] u128; vextq_u32 uint32x4_t [u32] u128; vextq_u64 uint64x2_t [u64] u128;
        vextq_s8 int8x16_t [i8] u128; vext_u8 uint8x8_t [u8] u64;
    }

    pub fn vcntq_u8(x: uint8x16_t) -> uint8x16_t { uint8x16_t::of(x.lanes().map(|lane| lane.count_ones() as u8)) }

    // Halves; and sums and products of narrow lanes in lanes twice as wide.
    macro_rules! halves {
        ($($low:ident $high:ident $combine:ident $r:ident $h:ident;)*) => { $(
            pub fn $low(x: $r) -> $h { $h(x.0 as u64) }
            pub fn $high(x: $r) -> $h { $h((x.0 >> 64) as u64) }
            pub fn $combine(low: $h, high: $h) -> $r { $r(low.0 as u128 | (high.0 as u128) << 64) }
        )* };
    }

    halves! {
        vget_low_u8 vget_high_u8 vcombine_u8 uint8x16_t uint8x8_t;
        vget_low_u16 vget_high_u16 vcombine_u16 uint16x8_t uint16x4_t;
        vget_low_u32 vget_high_u32 vcombine_u32 uint32x4_t uint32x2_t;
        vget_low_u64 vget_high_u64 vcombine_u64 uint64x2_t uint64x1_t;
        vget_low_s8 vget_high_s8 vcombine_s8 int8x16_t int8x8_t;
    }

    macro_rules! widening {
        ($($addw:ident $addl:ident $mull:ident $mlal:ident $movl:ident $paddl:ident $padal:ident $h:ident $r:ident $w:ident [$t:ident; $n:literal];)*) => { $(
            pub fn $movl(x: $h) -> $w {
                let x = x.lanes();
                let mut out = [0 as $t; $n];
                let mut i = 0;
                while i < $n {
                    out[i] = x[i] as $t;
                    i += 1;
                }
                $w::of(out)
            }
            pub fn $addw(a: $w, b: $h) -> $w {
                let (mut out, b) = (a.lanes(), b.lanes());
                let mut i = 0;
                while i < $n {
                    out[i] = out[i].wrapping_add(b[i] as $t);
                    i += 1;
                }
                $w::of(out)
            }
            pub fn $addl(a: $h, b: $h) -> $w { $addw($movl(a), b) }
            pub fn $mlal(sum: $w, a: $h, b: $h) -> $w {
                let (mut out, a, b) = (sum.lanes(), a.lanes(), b.lanes());
                let mut i = 0;
                while i < $n {
                    out[i] = out[i].wrapping_add(a[i] as $t * b[i] as $t);
                    i += 1;
                }
                $w::of(out)
            }
            pub fn $mull(a: $h, b: $h) -> $w { $mlal($w(0), a, b) }
            pub fn $padal(sum: $w, x: $r) -> $w {
                let (mut out, x) = (sum.lanes(), x.lanes());
                let mut i = 0;
                while i < $n {
                    out[i] = out[i].wrapping_add(x[2 * i] as $t + x[2 * i + 1] as $t);
                    i += 1;
                }
                $w::of(out)
            }
            pub fn $paddl(x: $r) -> $w { $padal($w(0), x) }
        )* };
    }

    widening! {
        vaddw_u8 vaddl_u8 vmull_u8 vmlal_u8 vmovl_u8 vpaddlq_u8 vpadalq_u8 uint8x8_t uint8x16_t uint16x8_t [u16; 8];
        vaddw_u16 vaddl_u16 vmull_u16 vmlal_u16 vmovl_u16 vpaddlq_u16 vpadalq_u16 uint16x4_t uint16x8_t uint32x4_t [u32; 4];
        vaddw_u32 vaddl_u32 vmull_u32 vmlal_u32 vmovl_u32 vpaddlq_u32 vpadalq_u32 uint32x2_t uint32x4_t uint64x2_t [u64; 2];
    }

    macro_rules! paired {
        ($($name:ident $r:ident $w:ident [$t:ident; $n:literal];)*) => { $(
            pub fn $name(x: $r) -> $w {
                let x = x.lanes();
                let mut out = [0 as $t; $n];
                let mut i = 0;
                while i < $n {
                    out[i] = x[2 * i] as $t + x[2 * i + 1] as $t;
                    i += 1;
                }
                $w::of(out)
            }
        )* };
    }
    paired! { vpaddl_u8 uint8x8_t uint16x4_t [u16; 4]; vpaddl_u16 uint16x4_t uint32x2_t [u32; 2]; vpaddl_u32 uint32x2_t uint64x1_t [u64; 1]; }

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
    #[derive(Clone, Copy)]
    #[repr(C, align(16))]
    pub struct poly64x2_t(u128);
    impl std::fmt::Debug for poly64x2_t {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_tuple("poly64x2_t").field(&(self.0 as u64)).field(&((self.0 >> 64) as u64)).finish()
        }
    }
    #[allow(non_camel_case_types)]
    #[derive(Clone, Copy, Debug)]
    #[repr(C, align(8))]
    pub struct poly64x1_t(u64);
    pub fn vcreate_p64(x: u64) -> poly64x1_t { poly64x1_t(x) }
    pub fn vcombine_p64(low: poly64x1_t, high: poly64x1_t) -> poly64x2_t { poly64x2_t(low.0 as u128 | (high.0 as u128) << 64) }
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
    pub fn vmull_high_p64(a: poly64x2_t, b: poly64x2_t) -> p128 { vmull_p64((a.0 >> 64) as u64, (b.0 >> 64) as u64) }
    pub fn vgetq_lane_p64(x: poly64x2_t, lane: i32) -> p64 { (x.0 >> (lane as u32 * 64)) as u64 }
    pub fn vreinterpretq_p64_u64(x: uint64x2_t) -> poly64x2_t { poly64x2_t(x.0) }
    pub fn vreinterpretq_u64_p64(x: poly64x2_t) -> uint64x2_t { uint64x2_t(x.0) }
    pub fn vreinterpretq_u64_p128(x: p128) -> uint64x2_t { uint64x2_t(x) }
    pub fn vreinterpretq_p128_u64(x: uint64x2_t) -> p128 { x.0 }

    // The same bits as other lanes. The first is the lowest, as the memory of these machines has it.
    macro_rules! views {
        ($($name:ident $from:ident -> $to:ident;)*) => { $(
            pub fn $name(x: $from) -> $to { $to(x.0) }
        )* };
    }

    views! {
        vreinterpretq_u16_u8 uint8x16_t -> uint16x8_t; vreinterpretq_u32_u8 uint8x16_t -> uint32x4_t;
        vreinterpretq_u64_u8 uint8x16_t -> uint64x2_t; vreinterpretq_s8_u8 uint8x16_t -> int8x16_t;
        vreinterpretq_u8_u16 uint16x8_t -> uint8x16_t; vreinterpretq_u64_u16 uint16x8_t -> uint64x2_t;
        vreinterpretq_u8_u32 uint32x4_t -> uint8x16_t; vreinterpretq_u64_u32 uint32x4_t -> uint64x2_t;
        vreinterpretq_u8_u64 uint64x2_t -> uint8x16_t; vreinterpretq_u32_u64 uint64x2_t -> uint32x4_t;
        vreinterpretq_u8_s8 int8x16_t -> uint8x16_t; vreinterpretq_u16_u32 uint32x4_t -> uint16x8_t;
        vreinterpretq_u32_u16 uint16x8_t -> uint32x4_t; vreinterpretq_u16_u64 uint64x2_t -> uint16x8_t;
        vreinterpret_u64_u8 uint8x8_t -> uint64x1_t; vreinterpret_u8_u64 uint64x1_t -> uint8x8_t;
        vreinterpret_u16_u8 uint8x8_t -> uint16x4_t; vreinterpret_u32_u8 uint8x8_t -> uint32x2_t;
        vreinterpret_s8_u8 uint8x8_t -> int8x8_t; vreinterpret_u8_s8 int8x8_t -> uint8x8_t;
    }

    // SHA-1 and SHA-256, as the ARM manual has them. Apple's processors have these, and rustc says so.
    fn sha256_rounds(mut x: [u32; 4], mut y: [u32; 4], w: [u32; 4]) -> ([u32; 4], [u32; 4]) {
        for k in w {
            let chosen = (y[0] & (y[1] ^ y[2])) ^ y[2];
            let most = (x[0] & x[1]) | ((x[0] | x[1]) & x[2]);
            let t = y[3].wrapping_add(y[0].rotate_right(6) ^ y[0].rotate_right(11) ^ y[0].rotate_right(25)).wrapping_add(chosen).wrapping_add(k);
            let next = t.wrapping_add(x[0].rotate_right(2) ^ x[0].rotate_right(13) ^ x[0].rotate_right(22)).wrapping_add(most);
            y = [t.wrapping_add(x[3]), y[0], y[1], y[2]];
            x = [next, x[0], x[1], x[2]];
        }
        (x, y)
    }
    pub fn vsha256hq_u32(abcd: uint32x4_t, efgh: uint32x4_t, wk: uint32x4_t) -> uint32x4_t {
        uint32x4_t::of(sha256_rounds(abcd.lanes(), efgh.lanes(), wk.lanes()).0)
    }
    pub fn vsha256h2q_u32(efgh: uint32x4_t, abcd: uint32x4_t, wk: uint32x4_t) -> uint32x4_t {
        uint32x4_t::of(sha256_rounds(abcd.lanes(), efgh.lanes(), wk.lanes()).1)
    }
    pub fn vsha256su0q_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        let (a, b) = (a.lanes(), b.lanes());
        let step = |x: u32, y: u32| (y.rotate_right(7) ^ y.rotate_right(18) ^ (y >> 3)).wrapping_add(x);
        uint32x4_t::of([step(a[0], a[1]), step(a[1], a[2]), step(a[2], a[3]), step(a[3], b[0])])
    }
    pub fn vsha256su1q_u32(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
        let (a, b, c) = (a.lanes(), b.lanes(), c.lanes());
        let step = |x: u32, y: u32, z: u32| (z.rotate_right(17) ^ z.rotate_right(19) ^ (z >> 10)).wrapping_add(x).wrapping_add(y);
        let (p, q) = (step(a[0], b[1], c[2]), step(a[1], b[2], c[3]));
        uint32x4_t::of([p, q, step(a[2], b[3], p), step(a[3], c[0], q)])
    }

    macro_rules! sha1_rounds {
        ($($name:ident |$b:ident, $c:ident, $d:ident| $e:expr;)*) => { $(
            pub fn $name(abcd: uint32x4_t, e: u32, wk: uint32x4_t) -> uint32x4_t {
                let (mut x, mut e) = (abcd.lanes(), e);
                for k in wk.lanes() {
                    let ($b, $c, $d) = (x[1], x[2], x[3]);
                    let next = e.wrapping_add(x[0].rotate_left(5)).wrapping_add($e).wrapping_add(k);
                    e = x[3];
                    x = [next, x[0], x[1].rotate_left(30), x[2]];
                }
                uint32x4_t::of(x)
            }
        )* };
    }
    sha1_rounds! {
        vsha1cq_u32 |b, c, d| (b & (c ^ d)) ^ d;
        vsha1pq_u32 |b, c, d| b ^ c ^ d;
        vsha1mq_u32 |b, c, d| (b & c) | ((b | c) & d);
    }
    pub fn vsha1h_u32(e: u32) -> u32 { e.rotate_left(30) }
    pub fn vsha1su0q_u32(a: uint32x4_t, b: uint32x4_t, c: uint32x4_t) -> uint32x4_t {
        let (a, b, c) = (a.lanes(), b.lanes(), c.lanes());
        uint32x4_t::of([a[0] ^ a[2] ^ c[0], a[1] ^ a[3] ^ c[1], a[2] ^ b[0] ^ c[2], a[3] ^ b[1] ^ c[3]])
    }
    pub fn vsha1su1q_u32(a: uint32x4_t, b: uint32x4_t) -> uint32x4_t {
        let (a, b) = (a.lanes(), b.lanes());
        let t = [a[0] ^ b[1], a[1] ^ b[2], a[2] ^ b[3], a[3]];
        uint32x4_t::of([t[0].rotate_left(1), t[1].rotate_left(1), t[2].rotate_left(1), t[3].rotate_left(1) ^ t[0].rotate_left(2)])
    }

    // ---- what `asm!` may say: `Parser::instructions` calls these ----
    // A register is its 128 bits, and an instruction a function named after it and the views it takes.
    pub trait AsmReg {
        fn put(self) -> u128;
        fn take(r: u128) -> Self;
    }
    macro_rules! in_registers {
        ($($t:ty: |$x:ident| $put:expr, |$r:ident| $take:expr;)*) => { $(
            impl AsmReg for $t {
                fn put(self) -> u128 { let $x = self; $put }
                fn take($r: u128) -> $t { $take }
            }
        )* };
    }
    in_registers! {
        f64: |x| x.to_bits() as u128, |r| f64::from_bits(r as u64);
        f32: |x| x.to_bits() as u128, |r| f32::from_bits(r as u32);
        u16: |x| x as u128, |r| r as u16;
        i16: |x| x as u16 as u128, |r| r as i16;
        uint16x4_t: |x| x.0 as u128, |r| uint16x4_t(r as u64);
        float32x2_t: |x| lanes_of(&x.0.map(|s| s.to_bits() as u64), 32), |r| float32x2_t([lane_s(r, 0), lane_s(r, 1)]);
        float32x4_t: |x| lanes_of(&x.0.map(|s| s.to_bits() as u64), 32), |r| float32x4_t([lane_s(r, 0), lane_s(r, 1), lane_s(r, 2), lane_s(r, 3)]);
        float64x2_t: |x| lanes_of(&x.0.map(|d| d.to_bits()), 64), |r| float64x2_t([lane_d(r, 0), lane_d(r, 1)]);
    }
    fn lanes_of(lanes: &[u64], bits: u32) -> u128 {
        lanes.iter().rev().fold(0, |r, lane| r << bits | *lane as u128)
    }
    fn lane_h(r: u128, i: u32) -> u16 { (r >> (16 * i)) as u16 }
    fn lane_s(r: u128, i: u32) -> f32 { f32::from_bits((r >> (32 * i)) as u32) }
    fn lane_d(r: u128, i: u32) -> f64 { f64::from_bits((r >> (64 * i)) as u64) }

    // Halves are worked out as doubles: rounding twice changes nothing for + - * /, as 53 >= 2 * 11 + 2.
    fn half_to_double(x: u16) -> f64 {
        let (e, m) = ((x >> 10 & 31) as i32, x & 1023);
        let sign = (x >> 15) as u64;
        if e == 31 {
            let quiet = if m == 0 { 0 } else { 1 << 51 };
            return f64::from_bits(sign << 63 | 0x7ff << 52 | (m as u64) << 42 | quiet);
        }
        let v = if e == 0 { m as f64 / 16777216.0 } else { (m + 1024) as f64 * 2f64.powi(e - 25) };
        if sign == 1 { -v } else { v }
    }
    fn double_to_half(x: f64) -> u16 {
        let bits = x.to_bits();
        let sign = (bits >> 63 << 15) as u16;
        if x.is_nan() {
            return sign | 0x7e00 | (bits >> 42 & 1023) as u16;
        }
        let a = x.abs();
        if a >= 65520.0 {
            return sign | 0x7c00;
        }
        let e = ((bits >> 52 & 2047) as i32 - 1023).max(-14);
        sign | (((e + 14) << 10) + (a * 2f64.powi(10 - e)).round_ties_even() as i32) as u16
    }
    fn of_halves(a: u16, b: u16, r: f64) -> u16 {
        let nan = |x: u16| x & 0x7fff > 0x7c00;
        let loud = |x: u16| nan(x) && x & 0x200 == 0;
        for (x, first) in [(a, loud(a)), (b, loud(b)), (a, nan(a)), (b, nan(b))] {
            if first {
                return x | 0x200;
            }
        }
        if r.is_nan() { 0x7e00 } else { double_to_half(r) }
    }

    // The general registers. Of what is above the 32 bits of an i32 nobody knows, which has a bit of its own here.
    pub trait AsmGeneral {
        fn put(self) -> u128;
        fn take(r: u128) -> Self;
    }
    #[rb("raise(Rust::Unsupported, \"the upper half of a register that was given 32 bits can be anything\")")]
    fn no_upper_half() -> !;
    macro_rules! in_general {
        ($($t:ident)* , $($s:ident)*) => {
            $(impl AsmGeneral for $t {
                fn put(self) -> u128 { self as u64 as u128 }
                fn take(r: u128) -> $t { if r >> 64 != 0 { no_upper_half() } else { r as u64 as $t } }
            })*
            $(impl AsmGeneral for $s {
                fn put(self) -> u128 { self as u32 as u128 | 1 << 64 }
                fn take(r: u128) -> $s { r as u32 as $s }
            })*
        };
    }
    in_general! { u64 i64 usize isize, u32 i32 }
    macro_rules! on_general {
        ($($x:ident $w:ident |$($a:ident),*| $e:expr;)*) => { $(
            // Up to bit 31 these only go by what is there; above, it is as unknown as before.
            pub fn $x($($a: u128),*) -> u128 { let open = $($a |)* 0; $(let $a = $a as u64;)* $e as u128 | open >> 64 << 64 }
            pub fn $w($($a: u128),*) -> u128 { $(let $a = $a as u32;)* $e as u128 }
        )* };
    }
    on_general! {
        asm_mov_x asm_mov_w |x| x;
        asm_add_x asm_add_w |x, y| x.wrapping_add(y);
        asm_sub_x asm_sub_w |x, y| x.wrapping_sub(y);
        asm_mul_x asm_mul_w |x, y| x.wrapping_mul(y);
        asm_and_x asm_and_w |x, y| x & y;
        asm_orr_x asm_orr_w |x, y| x | y;
        asm_eor_x asm_eor_w |x, y| x ^ y;
        asm_mvn_x asm_mvn_w |x| !x;
        asm_neg_x asm_neg_w |x| x.wrapping_neg();
    }
    macro_rules! on_floats {
        ($($d:ident $s:ident |$($x:ident),*| $e:expr;)*) => { $(
            pub fn $d($($x: u128),*) -> u128 { $(let $x = <f64 as AsmReg>::take($x);)* AsmReg::put($e) }
            pub fn $s($($x: u128),*) -> u128 { $(let $x = <f32 as AsmReg>::take($x);)* AsmReg::put($e) }
        )* };
    }
    on_floats! {
        asm_fadd_d asm_fadd_s |x, y| x + y;
        asm_fsub_d asm_fsub_s |x, y| x - y;
        asm_fmul_d asm_fmul_s |x, y| x * y;
        asm_fdiv_d asm_fdiv_s |x, y| x / y;
        asm_fmadd_d asm_fmadd_s |x, y, z| x.mul_add(y, z);
        asm_fsqrt_d asm_fsqrt_s |x| x.sqrt();
        asm_fabs_d asm_fabs_s |x| x.abs();
        asm_frintn_d asm_frintn_s |x| x.round_ties_even();
        asm_frinta_d asm_frinta_s |x| x.round();
        asm_frintm_d asm_frintm_s |x| x.floor();
        asm_frintp_d asm_frintp_s |x| x.ceil();
        asm_frintz_d asm_frintz_s |x| x.trunc();
    }
    macro_rules! on_halves {
        ($($name:ident $op:tt)*) => { $(
            pub fn $name(x: u128, y: u128) -> u128 {
                let (x, y) = (x as u16, y as u16);
                of_halves(x, y, half_to_double(x) $op half_to_double(y)) as u128
            }
        )* };
    }
    on_halves! { asm_fadd_h + asm_fsub_h - asm_fmul_h * asm_fdiv_h / }

    pub fn asm_fcvt_d_h(x: u128) -> u128 { half_to_double(x as u16).to_bits() as u128 }
    pub fn asm_fcvt_h_d(x: u128) -> u128 { double_to_half(lane_d(x, 0)) as u128 }
    pub fn asm_fcvt_d_s(x: u128) -> u128 { (lane_s(x, 0) as f64).to_bits() as u128 }
    pub fn asm_fcvt_s_d(x: u128) -> u128 { (lane_d(x, 0) as f32).to_bits() as u128 }
    pub fn asm_fcvt_s_h(x: u128) -> u128 { asm_fcvt_s_d(asm_fcvt_d_h(x)) }
    pub fn asm_fcvt_h_s(x: u128) -> u128 { asm_fcvt_h_d(asm_fcvt_d_s(x)) }
    pub fn asm_fcvtl_4s_4h(x: u128) -> u128 {
        lanes_of(&[0, 1, 2, 3].map(|i| asm_fcvt_s_h(lane_h(x, i) as u128) as u64), 32)
    }
    pub fn asm_fcvtl_2d_2s(x: u128) -> u128 { lanes_of(&[0, 1].map(|i| (lane_s(x, i) as f64).to_bits()), 64) }
    pub fn asm_fcvtl2_2d_4s(x: u128) -> u128 { asm_fcvtl_2d_2s(x >> 64) }
    pub fn asm_fcvtn_4h_4s(x: u128) -> u128 {
        lanes_of(&[0, 1, 2, 3].map(|i| double_to_half(lane_s(x, i) as f64) as u64), 16)
    }
    pub fn asm_fcvtn_2s_2d(x: u128) -> u128 {
        lanes_of(&[0, 1].map(|i| (lane_d(x, i) as f32).to_bits() as u64), 32)
    }
    // Leaves the lower half of its target alone, so that comes first.
    pub fn asm_fcvtn2_4s_2d(to: u128, x: u128) -> u128 { to & u64::MAX as u128 | asm_fcvtn_2s_2d(x) << 64 }
}
