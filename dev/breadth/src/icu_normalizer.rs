//# icu_normalizer = "2"
use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
fn main() {
    let nfc = ComposingNormalizerBorrowed::new_nfc();
    println!("{:?} {}", nfc.normalize("a\u{0308}"), nfc.is_normalized("\u{e4}"));
    let nfkd = DecomposingNormalizerBorrowed::new_nfkd();
    println!("{:?}", nfkd.normalize("ﬁ ẛ̣ 각"));
}
