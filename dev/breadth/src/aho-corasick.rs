//# aho-corasick = "1"
use aho_corasick::{AhoCorasick, MatchKind, PatternID};
fn main() {
    let patterns = &["apple", "maple", "Snapple"];
    let haystack = "Nobody likes maple in their apple flavored Snapple.";
    let ac = AhoCorasick::new(patterns).unwrap();
    let mut matches = vec![];
    for mat in ac.find_iter(haystack) {
        matches.push((mat.pattern(), mat.start(), mat.end()));
    }
    println!("{matches:?} {}", matches[0].0 == PatternID::must(1));
    let ac = AhoCorasick::builder().ascii_case_insensitive(true).match_kind(MatchKind::LeftmostFirst).build(["append", "appendage", "app"]).unwrap();
    println!("{:?}", ac.find("Append the app"));
    println!("{}", ac.replace_all("append the app to the appendage", &["x", "y", "z"]));
}
