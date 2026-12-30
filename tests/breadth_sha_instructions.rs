// What aarch64 has for SHA-1 and SHA-256, one step at a time. Elsewhere there is nothing to see.
#[cfg(all(target_arch = "aarch64", target_feature = "sha2"))]
fn main() {
    use std::arch::aarch64::*;
    let mut seed = 0x9E37_79B9u32;
    let mut four = || {
        let mut out = [0u32; 4];
        for x in &mut out {
            seed = seed.wrapping_mul(0x0019_660D).wrapping_add(0x3C6E_F35F);
            *x = seed ^ (seed >> 13);
        }
        out
    };
    for _ in 0..5 {
        let (a, b, c) = (four(), four(), four());
        unsafe {
            let (x, y, z) = (vld1q_u32(a.as_ptr()), vld1q_u32(b.as_ptr()), vld1q_u32(c.as_ptr()));
            println!("{:x?} {:x?}", vsha256hq_u32(x, y, z), vsha256h2q_u32(x, y, z));
            println!("{:x?} {:x?}", vsha256su0q_u32(x, y), vsha256su1q_u32(x, y, z));
            println!("{:x?} {:x?} {:x?}", vsha1cq_u32(x, b[0], z), vsha1pq_u32(x, b[1], z), vsha1mq_u32(x, b[2], z));
            println!("{:x} {:x?} {:x?}", vsha1h_u32(a[0]), vsha1su0q_u32(x, y, z), vsha1su1q_u32(x, y));
        }
    }
}
#[cfg(not(all(target_arch = "aarch64", target_feature = "sha2")))]
fn main() {
    println!("nothing");
}
