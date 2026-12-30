use std::panic::catch_unwind;
fn main() {
    println!("{:?}", catch_unwind(|| std::ptr::null::<u8>().align_offset(3)).is_err());
    println!("{:?}", catch_unwind(|| { let _ = (&7u32 as *const u32).align_offset(0); }).is_err());
    println!("{:?}", catch_unwind(|| { let _ = std::ptr::NonNull::<u16>::dangling().align_offset(6); }).is_err());
    println!("{:?}", catch_unwind(|| { let _ = std::ptr::null_mut::<()>().align_offset(8); }).is_err());
    std::hint::black_box(0 as *const [u64; 1 << 63]);
    let p: *const [[u8; usize::MAX]; 4] = std::ptr::null();
    println!("{:?} {}", p, p.is_null());
}
