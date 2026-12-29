//# regex-automata = "0.4"
use regex_automata::{meta::Regex, Anchored, Input, Match};
fn main() {
    let re = Regex::new(r"[0-9]{4}-[0-9]{2}-[0-9]{2}").unwrap();
    println!("{:?}", re.find("on 2010-03-14 it"));
    println!("{}", re.is_match("no date"));
    let all: Vec<Match> = re.find_iter("2010-03-14 and 2011-01-02").collect();
    println!("{all:?}");
    let re = Regex::new_many(&["[a-z]+", "[0-9]+"]).unwrap();
    for m in re.find_iter("abc 123 x9") {
        println!("{:?} {:?}", m.pattern(), m.span());
    }
    println!("{:?}", re.find(Input::new("  abc").anchored(Anchored::Yes)));
}
