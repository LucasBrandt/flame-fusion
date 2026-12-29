//# regex-syntax = "0.8"
use regex_syntax::{hir::Hir, Parser};
fn main() {
    let hir = Parser::new().parse("a|b").unwrap();
    println!("{:?}", hir == Hir::alternation(vec![Hir::literal("a".as_bytes()), Hir::literal("b".as_bytes())]));
    println!("{hir:?}");
    let hir = Parser::new().parse(r"(?i)[a-c]+\s?x{2,5}(?P<n>\d)").unwrap();
    println!("{hir}");
    println!("{:?} {:?}", hir.properties().minimum_len(), hir.properties().explicit_captures_len());
    println!("{}", Parser::new().parse(r"a(b").unwrap_err());
}
