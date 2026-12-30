// refused: there is no assembler in Ruby
use std::arch::asm;

fn main() {
    let x: u64;
    unsafe {
        #[cfg(target_arch = "aarch64")]
        asm!("mrs {}, cntfrq_el0", out(reg) x);
        #[cfg(target_arch = "x86_64")]
        asm!("mov {}, 5", out(reg) x);
    }
    println!("{}", x > 0);
}
