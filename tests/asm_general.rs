use std::arch::{asm, global_asm};
global_asm!(""); global_asm!("mov x0, {}", const 5); global_asm!("nop", "// x: y\nadd x1, x1, #3");
fn cg<const X: usize>() -> usize { unsafe { let a: usize; asm!("mov {}, {}", out(reg) a, const X); a } }
fn yes(v: &mut bool) { unsafe { asm!("b {}", label { *v = true; }); } }
fn no(v: &mut bool) { unsafe { asm!("nop", "/* {} */", label { *v = true; }); } }
fn early(x: i32) -> i32 { unsafe { asm!("b {l}", l = label { if x > 3 { return 9; } }); } x }
fn side(v: &mut Vec<i32>, x: i32) -> i32 { v.push(x); x }
fn main() {
    println!("{} {}", cg::<5>(), cg::<77>());
    let mut v = false; no(&mut v); print!("{v} "); yes(&mut v); println!("{v} {} {}", early(1), early(5));
    let a: i32; unsafe { asm!("", inout("x0") 435 => a); } println!("{a}");
    let a: i32; unsafe { asm!("add {0:w}, {0:w}, {1:w}", inout(reg) i32::MAX => a, in(reg) 1i32); } println!("{a}");
    let mut a = u64::MAX; unsafe { asm!("add {a}, {a}, #2", "mul {a}, {a}, {b}", a = inout(reg) a, b = in(reg) 21u64, options(pure, nomem, nostack)); } println!("{a}");
    let (x, y): (u64, u64); unsafe { asm!("mov {}, {:x}", "sub {}, {}, {}", out(reg) x, in(reg) 7u64, lateout(reg) y, in(reg) 3u64, in(reg) 5u64); } println!("{x} {}", y as i64);
    let y: u64; unsafe { asm!("mov {0}, {1}", "neg {2}, {0}", out(reg) _, const -3i32 as i64, out(reg) y); } println!("{y}");
    let y: u32; unsafe { asm!("mvn w3, w4", in("x4") 5u32, out("x3") y); } println!("{y}");
    let y: u64; unsafe { asm!("mov {0:w}, {1:w}", lateout(reg) y, in(reg) -1i32); } println!("{y}");
    let mut v = Vec::new(); let mut a = [0; 2]; unsafe { asm!("/* {} {} */", in(reg) side(&mut v, 1), inout(reg) side(&mut v, 2) => a[1], options(nostack)); asm!("", in("x7") side(&mut v, 4)); asm!("dmb ish"); asm!("isb", "yield"); } println!("{v:?} {a:?}");
    let (s, t): (u64, u64); unsafe { asm!("eor {0}, {2}, {3}", "orr {1}, {2}, {3}", "and {1}, {1}, {0}", out(reg) s, out(reg) t, in(reg) 12u64, in(reg) 10u64); } println!("{s} {t}");
    unsafe { asm!("nop", out("x1") _, out("v0") _, clobber_abi("C")); }
}
