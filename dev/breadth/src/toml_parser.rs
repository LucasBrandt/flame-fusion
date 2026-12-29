//# toml_parser = "1"
use toml_parser::{parser::{parse_document, Event}, ErrorSink, ParseError, Source};
fn main() {
    let src = Source::new("a = 1 # c\n[b]\nc = [\"x\", 2]\n");
    let tokens = src.lex().into_vec();
    println!("{}", tokens.len());
    let mut events: Vec<Event> = vec![];
    let mut err: Option<ParseError> = None;
    parse_document(&tokens, &mut |e: Event| events.push(e), &mut err);
    for e in &events { println!("{:?} {:?} {:?}", e.kind(), e.encoding(), e.span()) }
    println!("{err:?}");
    (&mut err as &mut dyn ErrorSink).report_error(ParseError::new("own"));
    println!("{:?}", err.map(|e| e.description().to_string()));
}
