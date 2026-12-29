//# unicode-bidi = "0.3"
use unicode_bidi::{bidi_class, BidiInfo, Level};
fn main() {
    let text = "אבג\u{5D0}abc 12";
    let info = BidiInfo::new(text, None);
    let para = &info.paragraphs[0];
    println!("{} {:?}", para.level.is_rtl(), info.levels.iter().map(|l| l.number()).collect::<Vec<_>>());
    println!("{:?} {}", info.reorder_line(para, para.range.clone()), info.has_rtl());
    println!("{:?} {:?}", bidi_class('א'), Level::ltr());
}
