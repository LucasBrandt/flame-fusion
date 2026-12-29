//! A lexer for a toy language, and a count of what it found.
use logos::{Lexer, Logos};
use std::collections::BTreeMap;

#[derive(Default, Debug, Clone, PartialEq)]
enum LexError {
    #[default]
    Unknown,
    Number(std::num::ParseIntError),
}
impl From<std::num::ParseIntError> for LexError {
    fn from(e: std::num::ParseIntError) -> Self {
        LexError::Number(e)
    }
}

#[derive(Default)]
struct State {
    line: usize,
}

fn newline(lex: &mut Lexer<Token>) -> logos::Skip {
    lex.extras.line += 1;
    logos::Skip
}

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t]+", error = LexError, extras = State)]
enum Token {
    #[token("let")]
    Let,
    #[token("fn")]
    Fn,
    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_owned())]
    Ident(String),
    #[regex("[0-9]+", |lex| lex.slice().parse::<u32>())]
    Number(u32),
    #[regex(r#""([^"\\]|\\.)*""#, |lex| lex.slice()[1..lex.slice().len() - 1].to_string())]
    Text(String),
    #[token("=")]
    #[token("==")]
    Equals,
    #[regex(r"[-+*/]")]
    Operator,
    #[regex("//[^\n]*", logos::skip)]
    #[token("\n", newline)]
    Newline,
}

fn main() {
    let src = "let x = 41 + one // note\nfn y == \"a \\\" b\"\n letter 99999999999 $ let";
    let mut lex = Token::lexer(src);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    while let Some(t) = lex.next() {
        println!("{}:{:?} {:?} {:?}", lex.extras.line, lex.span(), lex.slice(), t);
        let kind = match t {
            Ok(t) => format!("{t:?}").split('(').next().unwrap().to_string(),
            Err(_) => "error".into(),
        };
        *kinds.entry(kind).or_default() += 1;
    }
    println!("{kinds:?}");
    println!("{:?}", Token::lexer("a*b").spanned().map(|(t, s)| (t.is_ok(), s)).collect::<Vec<_>>());
}
