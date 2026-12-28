#[repr(C)] struct Align8<T>(T); #[repr(C)] struct Align64<T>(T);
static START: Align8<[u8; 3]> = Align8([1, 2, 3]);
static LEAF: Align64<[u8; 4]> = Align64([4, 5, 6, 7]);
fn main() { let c = 1usize; let chunk = *START.0.get(c).unwrap_or(&0); println!("{} {}", chunk, START.0[2]); println!("{}", unsafe { LEAF.0.get_unchecked(3) }.wrapping_shr(1) & 1 != 0); let t = ((1, 2), 3); println!("{}", t.0.1); }
