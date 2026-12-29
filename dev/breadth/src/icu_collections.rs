//# icu_collections = { version = "2", features = ["alloc"] }
use icu_collections::codepointinvlist::{CodePointInversionList, CodePointInversionListBuilder};
use icu_collections::codepointtrie::planes;
fn main() {
    let mut b = CodePointInversionListBuilder::new();
    b.add_range('A'..='Z');
    b.add_char('x');
    b.remove_char('C');
    let s: CodePointInversionList = b.build();
    println!("{} {} {}", s.contains('B'), s.contains('C'), s.size());
    println!("{:?}", s.iter_ranges().collect::<Vec<_>>());
    println!("{}", planes::get_planes_trie().get32(0x20000));
}
