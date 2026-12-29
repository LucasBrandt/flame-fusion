//! Turtle commands with a custom error type, plus a tour of smaller combinators.
use nom::branch::{alt, permutation};
use nom::bytes::complete::{tag, tag_no_case, take};
use nom::character::complete::{alphanumeric1, char, digit1, hex_digit1, multispace0, multispace1, none_of, satisfy, space1, u32 as number};
use nom::combinator::{all_consuming, consumed, fail, iterator, map_res, not, opt, recognize, rest_len, value};
use nom::error::{Error as NomError, ErrorKind, FromExternalError, ParseError};
use nom::multi::{many0_count, many1, many_m_n, separated_list0, separated_list1};
use nom::sequence::{delimited, preceded, separated_pair, terminated};
use nom::{Err, Finish, IResult, Parser};
use std::{fmt, num::ParseIntError};

#[derive(Debug, Clone, PartialEq)]
enum Step {
    Move(i32),
    Turn(i32),
    Pen(Option<(u8, u8, u8)>),
    Repeat(u32, Vec<Step>),
}

#[derive(Debug, PartialEq)]
enum SyntaxError {
    Unknown { near: String, kind: ErrorKind },
    BadColor(ParseIntError),
    TooManyRepeats(u32),
}
impl ParseError<&str> for SyntaxError {
    fn from_error_kind(i: &str, kind: ErrorKind) -> Self {
        SyntaxError::Unknown { near: i.chars().take(8).collect(), kind }
    }
    fn append(_: &str, _: ErrorKind, other: Self) -> Self {
        other
    }
}
impl FromExternalError<&str, ParseIntError> for SyntaxError {
    fn from_external_error(_: &str, _: ErrorKind, e: ParseIntError) -> Self {
        SyntaxError::BadColor(e)
    }
}
impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyntaxError::Unknown { near, kind } => write!(f, "syntax error near `{near}` ({})", kind.description()),
            SyntaxError::BadColor(e) => write!(f, "bad colour: {e}"),
            SyntaxError::TooManyRepeats(n) => write!(f, "refusing to repeat {n} times"),
        }
    }
}
type Res<'a, T> = IResult<&'a str, T, SyntaxError>;

fn color(i: &str) -> Res<'_, (u8, u8, u8)> {
    let part = || map_res(take(2usize), |s: &str| u8::from_str_radix(s, 16));
    preceded(char('#'), nom::combinator::cut((part(), part(), part()))).parse(i)
}

fn step(i: &str) -> Res<'_, Step> {
    let signed = |word: &'static str, sign: i32| preceded((tag_no_case(word), space1), number).map(move |n| sign * n as i32);
    alt((
        signed("fd", 1).or(signed("forward", 1)).or(signed("bk", -1)).map(Step::Move),
        alt((signed("rt", 1), signed("lt", -1))).map(Step::Turn),
        value(Step::Pen(None), tag("penup")),
        preceded((tag("pen"), space1), color).map(|c| Step::Pen(Some(c))),
        repeat,
    ))
    .parse(i)
}

fn repeat(i: &str) -> Res<'_, Step> {
    let (i, n) = delimited((tag("repeat"), space1), number, multispace0).parse(i)?;
    if n > 1000 {
        return Err(Err::Failure(SyntaxError::TooManyRepeats(n)));
    }
    let (i, steps) = delimited(char('['), program, nom::combinator::cut(char(']'))).parse(i)?;
    Ok((i, Step::Repeat(n, steps)))
}

fn program(i: &str) -> Res<'_, Vec<Step>> {
    delimited(multispace0, separated_list0(multispace1, step), multispace0).parse(i)
}

fn compile(src: &str) -> Result<Vec<Step>, SyntaxError> {
    all_consuming(program).parse(src).finish().map(|(_, steps)| steps)
}
type E<'a> = NomError<&'a str>;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for src in [
        "fd 10 rt 90 FORWARD 5", "repeat 3 [ fd 10 rt 90 repeat 2 [lt 180] ] bk 4", "pen #ff8000 penup", "", "fd", "fd 10 jump 3",
        "pen #ff80zz", "pen #ff", "repeat 5000 [fd 1]", "repeat 2 [fd 1", "fd 99999999999",
    ] {
        match compile(src) {
            Ok(steps) => println!("{src:?}\n  {steps:?}"),
            Err(e) => println!("{src:?}\n  {e}"),
        }
    }
    println!("-- combinator tour");
    println!("{:?}", permutation((tag::<_, _, E>("a"), tag("b"), tag("c"))).parse("cab!"));
    println!("{:?}", consumed(separated_pair(alphanumeric1::<&str, E>, char('='), digit1)).parse("k9=42;"));
    println!("{:?}", recognize((satisfy(|c| c.is_uppercase()), many0_count(none_of::<_, _, E>(" ")))).parse("Hello world"));
    println!("{:?}", many_m_n(2, 3, terminated(hex_digit1::<&str, E>, char(':'))).parse("de:ad:be:ef"));
    println!("{:?} {:?}", opt(not(tag::<_, _, E>("x"))).parse("x"), rest_len::<_, E>("four"));
    println!("{:?}", alt((tag::<_, _, E>("one"), fail())).parse("two"));
    println!("{:?}", many1(alt((tag::<_, _, E>("ab"), tag("a")))).parse("aabab"));
    println!("{:?}", tag::<_, _, E>("é").and(tag("ß")).parse("éßx"));
    let mut words = iterator("one, two, three; four", terminated(alphanumeric1::<_, E>, opt(tag(", "))));
    let lengths: Vec<usize> = words.by_ref().map(str::len).collect();
    println!("{lengths:?} then {:?}", words.finish());
    let list = all_consuming(separated_list1(char(','), digit1::<&str, E>)).parse("1,2,,3").finish();
    let (_, numbers) = list.map_err(|e| e.cloned())?;
    println!("not printed: {numbers:?}");
    Ok(())
}
