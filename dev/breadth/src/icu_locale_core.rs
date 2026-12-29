//# icu_locale_core = { version = "2", features = ["alloc"] }
use icu_locale_core::{langid, locale, subtags::{language, Region}, LanguageIdentifier, Locale};
fn main() {
    let li: LanguageIdentifier = "EN-latn-us".parse().unwrap();
    println!("{li} {:?} {}", li.script, li.language == language!("en"));
    println!("{} {}", li == langid!("en-Latn-US"), locale!("de-AT"));
    let l: Locale = "en-US-u-hc-h12-ca-buddhist-t-de".parse().unwrap();
    println!("{l} {:?} {}", l.id.region.map(|r: Region| r.to_string()), l.extensions.unicode.keywords);
    println!("{:?}", "x".parse::<Locale>());
}
