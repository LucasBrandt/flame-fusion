//# icu_properties = "2"
use icu_properties::props::{Alphabetic, EastAsianWidth, GeneralCategory, Script, WhiteSpace};
use icu_properties::{CodePointMapData, CodePointSetData};
fn main() {
    let a = CodePointSetData::new::<Alphabetic>();
    println!("{} {}", a.contains('é'), a.contains('1'));
    println!("{:?}", CodePointMapData::<GeneralCategory>::new().get('木'));
    println!("{}", CodePointMapData::<Script>::new().get('木') == Script::Han);
    println!("{:?} {}", CodePointMapData::<EastAsianWidth>::new().get('A'), CodePointSetData::new::<WhiteSpace>().contains('\u{a0}'));
}
