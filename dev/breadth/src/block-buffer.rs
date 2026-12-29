//# block-buffer = "0.12"
use block_buffer::{array::typenum::U4, EagerBuffer};
fn main() {
    let mut buf = EagerBuffer::<U4>::default();
    let mut blocks = Vec::new();
    buf.digest_blocks(b"ab", |b| blocks.push(format!("{b:?}")));
    println!("{} {}", blocks.len(), buf.get_pos());
    buf.digest_blocks(b"cdefghi", |b| blocks.push(format!("{b:?}")));
    println!("{blocks:?} {} {:?}", buf.get_pos(), buf.get_data());
    println!("{:?}", buf.pad_with_zeros());
}
