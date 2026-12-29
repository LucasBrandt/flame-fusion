//# memoffset = "0.9"
use memoffset::{offset_of, offset_of_tuple, span_of};
#[repr(C, packed)]
struct Help { help_me: u32, before: [u8; 17], a: u64 }
#[repr(C)]
struct S { a: u8, b: u32, c: u16 }
fn main() {
    println!("{} {}", offset_of!(Help, a), offset_of!(S, c));
    println!("{:?} {:?}", span_of!(S, b), span_of!(S, a..c));
    println!("{}", offset_of_tuple!((u32, u32), 0) % 4);
    let h = Help { help_me: 1, before: [0; 17], a: 2 };
    println!("{} {}", { h.a }, h.help_me as usize + h.before.len());
}
