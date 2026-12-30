// Every instruction on lanes, with random ones and those at the edges, against what the processor does.
use std::arch::aarch64::*;

struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 ^ self.0 >> 31
    }
}

fn note(sum: &mut u64, x: u64) {
    *sum = (*sum ^ x).wrapping_mul(0x100000001b3).rotate_left(23);
}

trait Lanes: Copy {
    fn random(r: &mut Random) -> Self;
    fn note(self, sum: &mut u64);
}
macro_rules! lanes {
    ($($t:ident $lane:ident $n:literal $load:ident $store:ident;)*) => { $(
        impl Lanes for $t {
            fn random(r: &mut Random) -> $t {
                let mut lanes = [0 as $lane; $n];
                for lane in &mut lanes {
                    let x = r.next();
                    *lane = match x % 11 {
                        0 => 0,
                        1 => $lane::MAX,
                        2 => $lane::MIN,
                        3 => 1,
                        4 => $lane::MAX / 2 + 1,
                        5 => $lane::MAX / 2,
                        6 => (x >> 8) as $lane & 15,
                        _ => (x >> 8) as $lane,
                    };
                }
                unsafe { $load(lanes.as_ptr()) }
            }
            fn note(self, sum: &mut u64) {
                let mut lanes = [0 as $lane; $n];
                unsafe { $store(lanes.as_mut_ptr(), self) };
                for lane in lanes {
                    note(sum, lane as u64);
                }
            }
        }
    )* };
}
lanes! {
    uint8x16_t u8 16 vld1q_u8 vst1q_u8;
    uint16x8_t u16 8 vld1q_u16 vst1q_u16;
    uint32x4_t u32 4 vld1q_u32 vst1q_u32;
    uint64x2_t u64 2 vld1q_u64 vst1q_u64;
    int8x16_t i8 16 vld1q_s8 vst1q_s8;
    uint8x8_t u8 8 vld1_u8 vst1_u8;
    uint16x4_t u16 4 vld1_u16 vst1_u16;
    uint32x2_t u32 2 vld1_u32 vst1_u32;
    uint64x1_t u64 1 vld1_u64 vst1_u64;
    int8x8_t i8 8 vld1_s8 vst1_s8;
}

macro_rules! one {
    ($r:ident $($name:ident $a:ident;)*) => { $(
        let mut sum = 0;
        for _ in 0..12 {
            unsafe { $name($a::random($r)) }.note(&mut sum);
        }
        println!("{} {:016x}", stringify!($name), sum);
    )* };
}
macro_rules! two {
    ($r:ident $($name:ident $a:ident $b:ident;)*) => { $(
        let mut sum = 0;
        for i in 0..24 {
            let a = $a::random($r);
            // Now and then the same bits twice, or nearly.
            unsafe { $name(a, $b::random($r)) }.note(&mut sum);
            if i % 4 == 0 {
                unsafe { $name(std::mem::transmute_copy(&a), std::mem::transmute_copy(&(a, a))) }.note(&mut sum);
            }
        }
        println!("{} {:016x}", stringify!($name), sum);
    )* };
}
macro_rules! by {
    ($r:ident $($name:ident $a:ident [$($n:literal)*];)*) => { $(
        let mut sum = 0;
        for _ in 0..4 {
            let a = $a::random($r);
            $(unsafe { $name::<$n>(a) }.note(&mut sum);)*
        }
        println!("{} {:016x}", stringify!($name), sum);
    )* };
}
macro_rules! from_both {
    ($r:ident $($name:ident $a:ident [$($n:literal)*];)*) => { $(
        let mut sum = 0;
        for _ in 0..4 {
            let (a, b) = ($a::random($r), $a::random($r));
            $(unsafe { $name::<$n>(a, b) }.note(&mut sum);)*
        }
        println!("{} {:016x}", stringify!($name), sum);
    )* };
}
macro_rules! single {
    ($r:ident $($dup:ident $mov:ident $get:ident $set:ident $a:ident $lane:ident [$($n:literal)*];)*) => { $(
        let mut sum = 0;
        for _ in 0..4 {
            let a = $a::random($r);
            $(
                note(&mut sum, unsafe { $get::<$n>(a) } as u64);
                unsafe { $set::<$n>($r.next() as $lane, a) }.note(&mut sum);
            )*
            unsafe { $dup($r.next() as $lane) }.note(&mut sum);
            unsafe { $mov($r.next() as $lane) }.note(&mut sum);
        }
        println!("{} {:016x}", stringify!($dup), sum);
    )* };
}
macro_rules! across {
    ($r:ident $($name:ident $a:ident;)*) => { $(
        let mut sum = 0;
        for _ in 0..12 {
            note(&mut sum, unsafe { $name($a::random($r)) } as u64);
        }
        println!("{} {:016x}", stringify!($name), sum);
    )* };
}
macro_rules! three {
    ($r:ident $($name:ident $a:ident $b:ident;)*) => { $(
        let mut sum = 0;
        for _ in 0..12 {
            unsafe { $name($a::random($r), $b::random($r), $b::random($r)) }.note(&mut sum);
        }
        println!("{} {:016x}", stringify!($name), sum);
    )* };
}

fn one_0(r: &mut Random) {
    one! { r
        vmvnq_u8 uint8x16_t;
        vmvn_u8 uint8x8_t;
        vmovn_u16 uint16x8_t;
        vrev16q_u8 uint8x16_t;
        vrev32q_u8 uint8x16_t;
        vrev64q_u8 uint8x16_t;
        vcntq_u8 uint8x16_t;
        vrev16_u8 uint8x8_t;
        vrev32_u8 uint8x8_t;
        vrev64_u8 uint8x8_t;
        vrev32q_u16 uint16x8_t;
        vrev64q_u16 uint16x8_t;
        vrev64q_u32 uint32x4_t;
        vcgez_s8 int8x8_t;
        vcltz_s8 int8x8_t;
        vcgezq_s8 int8x16_t;
        vcltzq_s8 int8x16_t;
        vget_low_u8 uint8x16_t;
        vget_high_u8 uint8x16_t;
        vget_low_u16 uint16x8_t;
        vget_high_u16 uint16x8_t;
        vget_low_u32 uint32x4_t;
        vget_high_u32 uint32x4_t;
        vget_low_u64 uint64x2_t;
    }
}

fn one_1(r: &mut Random) {
    one! { r
        vget_high_u64 uint64x2_t;
        vget_low_s8 int8x16_t;
        vget_high_s8 int8x16_t;
        vmovl_u8 uint8x8_t;
        vpaddlq_u8 uint8x16_t;
        vmovl_u16 uint16x4_t;
        vpaddlq_u16 uint16x8_t;
        vmovl_u32 uint32x2_t;
        vpaddlq_u32 uint32x4_t;
        vreinterpretq_u16_u8 uint8x16_t;
        vreinterpretq_u32_u8 uint8x16_t;
        vreinterpretq_u64_u8 uint8x16_t;
        vreinterpretq_s8_u8 uint8x16_t;
        vreinterpretq_u8_u16 uint16x8_t;
        vreinterpretq_u64_u16 uint16x8_t;
        vreinterpretq_u8_u32 uint32x4_t;
        vreinterpretq_u64_u32 uint32x4_t;
        vreinterpretq_u8_u64 uint64x2_t;
        vreinterpretq_u32_u64 uint64x2_t;
        vreinterpretq_u8_s8 int8x16_t;
        vreinterpretq_u16_u32 uint32x4_t;
        vreinterpretq_u32_u16 uint16x8_t;
        vreinterpretq_u16_u64 uint64x2_t;
        vreinterpret_u64_u8 uint8x8_t;
    }
}

fn one_2(r: &mut Random) {
    one! { r
        vreinterpret_u8_u64 uint64x1_t;
        vreinterpret_u16_u8 uint8x8_t;
        vreinterpret_u32_u8 uint8x8_t;
        vreinterpret_s8_u8 uint8x8_t;
        vreinterpret_u8_s8 int8x8_t;
    }
}

fn two_0(r: &mut Random) {
    two! { r
        vaddq_u8 uint8x16_t uint8x16_t;
        vsubq_u8 uint8x16_t uint8x16_t;
        vandq_u8 uint8x16_t uint8x16_t;
        vorrq_u8 uint8x16_t uint8x16_t;
        veorq_u8 uint8x16_t uint8x16_t;
        vbicq_u8 uint8x16_t uint8x16_t;
        vornq_u8 uint8x16_t uint8x16_t;
        vceqq_u8 uint8x16_t uint8x16_t;
        vcgtq_u8 uint8x16_t uint8x16_t;
        vcgeq_u8 uint8x16_t uint8x16_t;
        vcltq_u8 uint8x16_t uint8x16_t;
        vcleq_u8 uint8x16_t uint8x16_t;
        vtstq_u8 uint8x16_t uint8x16_t;
        vaddq_u16 uint16x8_t uint16x8_t;
        vsubq_u16 uint16x8_t uint16x8_t;
        vandq_u16 uint16x8_t uint16x8_t;
        vorrq_u16 uint16x8_t uint16x8_t;
        veorq_u16 uint16x8_t uint16x8_t;
        vbicq_u16 uint16x8_t uint16x8_t;
        vornq_u16 uint16x8_t uint16x8_t;
        vceqq_u16 uint16x8_t uint16x8_t;
        vcgtq_u16 uint16x8_t uint16x8_t;
        vcgeq_u16 uint16x8_t uint16x8_t;
        vcltq_u16 uint16x8_t uint16x8_t;
    }
}

fn two_1(r: &mut Random) {
    two! { r
        vcleq_u16 uint16x8_t uint16x8_t;
        vtstq_u16 uint16x8_t uint16x8_t;
        vaddq_u32 uint32x4_t uint32x4_t;
        vsubq_u32 uint32x4_t uint32x4_t;
        vandq_u32 uint32x4_t uint32x4_t;
        vorrq_u32 uint32x4_t uint32x4_t;
        veorq_u32 uint32x4_t uint32x4_t;
        vbicq_u32 uint32x4_t uint32x4_t;
        vornq_u32 uint32x4_t uint32x4_t;
        vceqq_u32 uint32x4_t uint32x4_t;
        vcgtq_u32 uint32x4_t uint32x4_t;
        vcgeq_u32 uint32x4_t uint32x4_t;
        vcltq_u32 uint32x4_t uint32x4_t;
        vcleq_u32 uint32x4_t uint32x4_t;
        vtstq_u32 uint32x4_t uint32x4_t;
        vaddq_u64 uint64x2_t uint64x2_t;
        vsubq_u64 uint64x2_t uint64x2_t;
        vandq_u64 uint64x2_t uint64x2_t;
        vorrq_u64 uint64x2_t uint64x2_t;
        veorq_u64 uint64x2_t uint64x2_t;
        vbicq_u64 uint64x2_t uint64x2_t;
        vornq_u64 uint64x2_t uint64x2_t;
        vceqq_u64 uint64x2_t uint64x2_t;
        vcgtq_u64 uint64x2_t uint64x2_t;
    }
}

fn two_2(r: &mut Random) {
    two! { r
        vcgeq_u64 uint64x2_t uint64x2_t;
        vcltq_u64 uint64x2_t uint64x2_t;
        vcleq_u64 uint64x2_t uint64x2_t;
        vtstq_u64 uint64x2_t uint64x2_t;
        vaddq_s8 int8x16_t int8x16_t;
        vsubq_s8 int8x16_t int8x16_t;
        vandq_s8 int8x16_t int8x16_t;
        vorrq_s8 int8x16_t int8x16_t;
        veorq_s8 int8x16_t int8x16_t;
        vbicq_s8 int8x16_t int8x16_t;
        vornq_s8 int8x16_t int8x16_t;
        vceqq_s8 int8x16_t int8x16_t;
        vcgtq_s8 int8x16_t int8x16_t;
        vcgeq_s8 int8x16_t int8x16_t;
        vcltq_s8 int8x16_t int8x16_t;
        vcleq_s8 int8x16_t int8x16_t;
        vtstq_s8 int8x16_t int8x16_t;
        vadd_u8 uint8x8_t uint8x8_t;
        vsub_u8 uint8x8_t uint8x8_t;
        vand_u8 uint8x8_t uint8x8_t;
        vorr_u8 uint8x8_t uint8x8_t;
        veor_u8 uint8x8_t uint8x8_t;
        vbic_u8 uint8x8_t uint8x8_t;
        vorn_u8 uint8x8_t uint8x8_t;
    }
}

fn two_3(r: &mut Random) {
    two! { r
        vceq_u8 uint8x8_t uint8x8_t;
        vcgt_u8 uint8x8_t uint8x8_t;
        vcge_u8 uint8x8_t uint8x8_t;
        vclt_u8 uint8x8_t uint8x8_t;
        vcle_u8 uint8x8_t uint8x8_t;
        vtst_u8 uint8x8_t uint8x8_t;
        vadd_u16 uint16x4_t uint16x4_t;
        vsub_u16 uint16x4_t uint16x4_t;
        vand_u16 uint16x4_t uint16x4_t;
        vorr_u16 uint16x4_t uint16x4_t;
        veor_u16 uint16x4_t uint16x4_t;
        vbic_u16 uint16x4_t uint16x4_t;
        vorn_u16 uint16x4_t uint16x4_t;
        vceq_u16 uint16x4_t uint16x4_t;
        vcgt_u16 uint16x4_t uint16x4_t;
        vcge_u16 uint16x4_t uint16x4_t;
        vclt_u16 uint16x4_t uint16x4_t;
        vcle_u16 uint16x4_t uint16x4_t;
        vtst_u16 uint16x4_t uint16x4_t;
        vadd_u32 uint32x2_t uint32x2_t;
        vsub_u32 uint32x2_t uint32x2_t;
        vand_u32 uint32x2_t uint32x2_t;
        vorr_u32 uint32x2_t uint32x2_t;
        veor_u32 uint32x2_t uint32x2_t;
    }
}

fn two_4(r: &mut Random) {
    two! { r
        vbic_u32 uint32x2_t uint32x2_t;
        vorn_u32 uint32x2_t uint32x2_t;
        vceq_u32 uint32x2_t uint32x2_t;
        vcgt_u32 uint32x2_t uint32x2_t;
        vcge_u32 uint32x2_t uint32x2_t;
        vclt_u32 uint32x2_t uint32x2_t;
        vcle_u32 uint32x2_t uint32x2_t;
        vtst_u32 uint32x2_t uint32x2_t;
        vadd_u64 uint64x1_t uint64x1_t;
        vsub_u64 uint64x1_t uint64x1_t;
        vand_u64 uint64x1_t uint64x1_t;
        vorr_u64 uint64x1_t uint64x1_t;
        veor_u64 uint64x1_t uint64x1_t;
        vbic_u64 uint64x1_t uint64x1_t;
        vorn_u64 uint64x1_t uint64x1_t;
        vceq_u64 uint64x1_t uint64x1_t;
        vcgt_u64 uint64x1_t uint64x1_t;
        vcge_u64 uint64x1_t uint64x1_t;
        vclt_u64 uint64x1_t uint64x1_t;
        vcle_u64 uint64x1_t uint64x1_t;
        vtst_u64 uint64x1_t uint64x1_t;
        vadd_s8 int8x8_t int8x8_t;
        vsub_s8 int8x8_t int8x8_t;
        vand_s8 int8x8_t int8x8_t;
    }
}

fn two_5(r: &mut Random) {
    two! { r
        vorr_s8 int8x8_t int8x8_t;
        veor_s8 int8x8_t int8x8_t;
        vbic_s8 int8x8_t int8x8_t;
        vorn_s8 int8x8_t int8x8_t;
        vceq_s8 int8x8_t int8x8_t;
        vcgt_s8 int8x8_t int8x8_t;
        vcge_s8 int8x8_t int8x8_t;
        vclt_s8 int8x8_t int8x8_t;
        vcle_s8 int8x8_t int8x8_t;
        vtst_s8 int8x8_t int8x8_t;
        vmaxq_u8 uint8x16_t uint8x16_t;
        vminq_u8 uint8x16_t uint8x16_t;
        vqsubq_u8 uint8x16_t uint8x16_t;
        vqaddq_u8 uint8x16_t uint8x16_t;
        vpaddq_u8 uint8x16_t uint8x16_t;
        vpmaxq_u8 uint8x16_t uint8x16_t;
        vpminq_u8 uint8x16_t uint8x16_t;
        vuzp1q_u8 uint8x16_t uint8x16_t;
        vuzp2q_u8 uint8x16_t uint8x16_t;
        vqtbl1q_u8 uint8x16_t uint8x16_t;
        vmax_u8 uint8x8_t uint8x8_t;
        vmin_u8 uint8x8_t uint8x8_t;
        vpadd_u8 uint8x8_t uint8x8_t;
        vpmax_u8 uint8x8_t uint8x8_t;
    }
}

fn two_6(r: &mut Random) {
    two! { r
        vpmin_u8 uint8x8_t uint8x8_t;
        vpaddq_u32 uint32x4_t uint32x4_t;
        vpmaxq_u32 uint32x4_t uint32x4_t;
        vpadd_u16 uint16x4_t uint16x4_t;
        vpadd_u32 uint32x2_t uint32x2_t;
        vcombine_u8 uint8x8_t uint8x8_t;
        vcombine_u16 uint16x4_t uint16x4_t;
        vcombine_u32 uint32x2_t uint32x2_t;
        vcombine_u64 uint64x1_t uint64x1_t;
        vcombine_s8 int8x8_t int8x8_t;
        vaddw_u8 uint16x8_t uint8x8_t;
        vaddl_u8 uint8x8_t uint8x8_t;
        vmull_u8 uint8x8_t uint8x8_t;
        vpadalq_u8 uint16x8_t uint8x16_t;
        vaddw_u16 uint32x4_t uint16x4_t;
        vaddl_u16 uint16x4_t uint16x4_t;
        vmull_u16 uint16x4_t uint16x4_t;
        vpadalq_u16 uint32x4_t uint16x8_t;
        vaddw_u32 uint64x2_t uint32x2_t;
        vaddl_u32 uint32x2_t uint32x2_t;
        vmull_u32 uint32x2_t uint32x2_t;
        vpadalq_u32 uint64x2_t uint32x4_t;
    }
}

fn three_0(r: &mut Random) {
    three! { r
        vmlal_u8 uint16x8_t uint8x8_t;
        vmlal_u16 uint32x4_t uint16x4_t;
        vmlal_u32 uint64x2_t uint32x2_t;
    }
}

fn shifted_0(r: &mut Random) {
    by! { r
        vshrq_n_u8 uint8x16_t [1 3 4 7 8];
        vshlq_n_u8 uint8x16_t [0 1 3 4 7];
        vshrq_n_u16 uint16x8_t [1 3 8 15 16];
        vshlq_n_u16 uint16x8_t [0 1 3 8 15];
        vshrq_n_u32 uint32x4_t [1 3 16 31 32];
        vshlq_n_u32 uint32x4_t [0 1 3 16 31];
        vshrq_n_u64 uint64x2_t [1 3 32 63 64];
        vshlq_n_u64 uint64x2_t [0 1 3 32 63];
        vshr_n_u8 uint8x8_t [1 3 4 7 8];
        vshl_n_u8 uint8x8_t [0 1 3 4 7];
        vshrn_n_u16 uint16x8_t [1 2 4 7 8];
    }
}

fn from_both_0(r: &mut Random) {
    from_both! { r
        vextq_u8 uint8x16_t [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15];
        vextq_u16 uint16x8_t [0 1 2 3 4 5 6 7];
        vextq_u32 uint32x4_t [0 1 2 3];
        vextq_u64 uint64x2_t [0 1];
        vextq_s8 int8x16_t [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15];
        vext_u8 uint8x8_t [0 1 2 3 4 5 6 7];
    }
}

fn single_0(r: &mut Random) {
    single! { r
        vdupq_n_u8 vmovq_n_u8 vgetq_lane_u8 vsetq_lane_u8 uint8x16_t u8 [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15];
        vdupq_n_u16 vmovq_n_u16 vgetq_lane_u16 vsetq_lane_u16 uint16x8_t u16 [0 1 2 3 4 5 6 7];
        vdupq_n_u32 vmovq_n_u32 vgetq_lane_u32 vsetq_lane_u32 uint32x4_t u32 [0 1 2 3];
        vdupq_n_u64 vmovq_n_u64 vgetq_lane_u64 vsetq_lane_u64 uint64x2_t u64 [0 1];
        vdupq_n_s8 vmovq_n_s8 vgetq_lane_s8 vsetq_lane_s8 int8x16_t i8 [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15];
        vdup_n_u8 vmov_n_u8 vget_lane_u8 vset_lane_u8 uint8x8_t u8 [0 1 2 3 4 5 6 7];
        vdup_n_u16 vmov_n_u16 vget_lane_u16 vset_lane_u16 uint16x4_t u16 [0 1 2 3];
        vdup_n_u32 vmov_n_u32 vget_lane_u32 vset_lane_u32 uint32x2_t u32 [0 1];
        vdup_n_u64 vmov_n_u64 vget_lane_u64 vset_lane_u64 uint64x1_t u64 [0];
        vdup_n_s8 vmov_n_s8 vget_lane_s8 vset_lane_s8 int8x8_t i8 [0 1 2 3 4 5 6 7];
    }
}

fn across_0(r: &mut Random) {
    across! { r
        vaddvq_u8 uint8x16_t;
        vmaxvq_u8 uint8x16_t;
        vminvq_u8 uint8x16_t;
        vaddvq_u16 uint16x8_t;
        vmaxvq_u16 uint16x8_t;
        vminvq_u16 uint16x8_t;
        vaddvq_u32 uint32x4_t;
        vmaxvq_u32 uint32x4_t;
        vminvq_u32 uint32x4_t;
        vaddv_u8 uint8x8_t;
        vmaxv_u8 uint8x8_t;
        vminv_u8 uint8x8_t;
    }
}

// Loads and stores through all kinds of pointers.
fn memory(r: &mut Random) {
    unsafe {
        let mut list: Vec<u8> = (0..40u8).map(|i| i * 5).collect();
        let mut sum = 0;
        for at in [0, 1, 5, 24] {
            vld1q_u8(list.as_ptr().add(at)).note(&mut sum);
            vld1_u8(list.as_ptr().add(at)).note(&mut sum);
            vld1q_u32(list.as_ptr().add(at) as *const u32).note(&mut sum);
            vld1q_s8(list.as_ptr().add(at) as *const i8).note(&mut sum);
            vst1q_u8(list.as_mut_ptr().add(at), uint8x16_t::random(r));
            vst1_u16(list.as_mut_ptr().add(at + 1) as *mut u16, uint16x4_t::random(r));
        }
        vld1q_u8("a text, and the bytes of it".as_ptr().add(3)).note(&mut sum);
        println!("{:?} {:x}", list, sum);
        let mut words = [1u32, 2, 3, 0xdeadbeef, 5];
        vst1q_u8(words.as_mut_ptr().add(1) as *mut u8, vld1q_u8(words.as_ptr() as *const u8));
        println!("{:x?}", words);
        vst1q_u32(words.as_mut_ptr(), vaddq_u32(vld1q_u32(words.as_ptr()), vdupq_n_u32(1)));
        println!("{:x?}", words);
        let layout = std::alloc::Layout::from_size_align(64, 16).unwrap();
        let raw = std::alloc::alloc(layout);
        raw.write_bytes(9, 64);
        vst1q_u16(raw.add(6) as *mut u16, uint16x8_t::random(r));
        vld1q_u64(raw as *const u64).note(&mut sum);
        println!("{:x} {}", sum, *raw.add(7));
        std::alloc::dealloc(raw, layout);
        let mut whole: [uint32x4_t; 2] = [vdupq_n_u32(3), vld1q_u32([1, 2, 3, 4].as_ptr())];
        let bytes = std::slice::from_raw_parts_mut(whole.as_mut_ptr() as *mut u8, 32);
        bytes[17] = 1;
        println!("{:?} {:?}", whole[1], bytes);
        let four: [u32; 4] = std::mem::transmute(whole[1]);
        let back: int8x16_t = std::mem::transmute(four);
        println!("{:?} {:?} {}", four, back, std::mem::size_of::<uint8x8_t>());
        println!("{:?} {:?}", vdup_n_s8(-3), vcombine_u64(vdup_n_u64(1), vdup_n_u64(u64::MAX)));
    }
}

fn main() {
    let r = &mut Random(42);
    one_0(r);
    one_1(r);
    one_2(r);
    two_0(r);
    two_1(r);
    two_2(r);
    two_3(r);
    two_4(r);
    two_5(r);
    two_6(r);
    three_0(r);
    shifted_0(r);
    from_both_0(r);
    single_0(r);
    across_0(r);
    memory(r);
}
