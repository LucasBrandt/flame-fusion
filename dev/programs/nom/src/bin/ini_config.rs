//! An INI dialect with typed values, comments, escapes and readable errors.
use nom::branch::alt;
use nom::bytes::complete::{escaped_transform, is_not, tag, tag_no_case, take_until, take_while1};
use nom::character::complete::{char, i64 as int, line_ending, multispace0, not_line_ending, space0};
use nom::combinator::{cut, eof, map, not, opt, peek, value, verify};
use nom::error::{context, ContextError, ErrorKind, ParseError};
use nom::multi::{many0, separated_list1};
use nom::sequence::{delimited, preceded, separated_pair, terminated};
use nom::{Finish, IResult, Parser};
use std::collections::BTreeMap;

/// A list of (remaining input, what went wrong), innermost first.
#[derive(Debug, Clone, PartialEq)]
struct Trace<'a>(Vec<(&'a str, String)>);
impl<'a> ParseError<&'a str> for Trace<'a> {
    fn from_error_kind(i: &'a str, kind: ErrorKind) -> Self {
        Trace(vec![(i, kind.description().to_lowercase())])
    }
    fn append(_: &'a str, _: ErrorKind, other: Self) -> Self {
        other
    }
    fn from_char(i: &'a str, c: char) -> Self {
        Trace(vec![(i, format!("expected {c:?}"))])
    }
}
impl<'a> ContextError<&'a str> for Trace<'a> {
    fn add_context(i: &'a str, ctx: &'static str, mut other: Self) -> Self {
        other.0.push((i, format!("in {ctx}")));
        other
    }
}

fn convert(src: &str, e: &Trace) -> String {
    let show = |(rest, what): &(&str, String)| {
        let before = &src[..src.len() - rest.len()];
        let line = before.matches('\n').count() + 1;
        let col = before.chars().rev().take_while(|c| *c != '\n').count() + 1;
        format!("  {line}:{col}: {what}\n")
    };
    e.0.iter().map(show).collect()
}
type Res<'a, T> = IResult<&'a str, T, Trace<'a>>;

#[derive(Debug, Clone, PartialEq)]
enum Value { Bool(bool), Int(i64), Str(String), List(Vec<Value>) }

fn string(i: &str) -> Res<'_, String> {
    let escape = alt((value("\n", tag("n")), value("\t", tag("t")), value("\\", tag("\\")), value("\"", tag("\""))));
    let body = map(opt(escaped_transform(is_not("\\\"\n"), '\\', escape)), Option::unwrap_or_default);
    context("string", preceded(char('"'), cut(terminated(body, char('"'))))).parse(i)
}

fn scalar(i: &str) -> Res<'_, Value> {
    alt((
        value(Value::Bool(true), alt((tag_no_case("true"), tag_no_case("yes")))),
        value(Value::Bool(false), alt((tag_no_case("false"), tag_no_case("no")))),
        map(int, Value::Int),
        map(string, Value::Str),
    ))
    .parse(i)
}

fn any_value(i: &str) -> Res<'_, Value> {
    let items = separated_list1((space0, char(','), space0), scalar);
    alt((map(delimited((char('['), space0), cut(items), cut((space0, char(']')))), Value::List), scalar)).parse(i)
}

fn blank(i: &str) -> Res<'_, ()> {
    let block = value((), (tag("/*"), cut(take_until("*/")), tag("*/")));
    let line = value((), (alt((char('#'), char(';'))), not_line_ending));
    value((), (multispace0, many0(terminated(alt((block, line)), multispace0)))).parse(i)
}

fn ident(i: &str) -> Res<'_, &str> {
    verify(take_while1(|c: char| c.is_alphanumeric() || "_-.".contains(c)), |s: &str| !s.starts_with('-')).parse(i)
}

fn section(i: &str) -> Res<'_, (&str, BTreeMap<String, Value>)> {
    let header = delimited(char('['), context("section name", cut(ident)), cut(char(']')));
    let end = (space0, opt((char('#'), not_line_ending)), alt((line_ending, eof)));
    let pair = separated_pair(preceded(not(peek(char('['))), ident), (space0, cut(char('=')), space0), context("value", cut(any_value)));
    let (i, name) = terminated(header, blank).parse(i)?;
    let (i, pairs) = many0(delimited(blank, pair, context("end of line", cut(end)))).parse(i)?;
    Ok((i, (name, pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())))
}

fn parse(src: &str) -> Result<Vec<(&str, BTreeMap<String, Value>)>, String> {
    let mut file = delimited(blank, many0(terminated(section, blank)), context("top level", eof));
    file.parse(src).finish().map(|(_, s)| s).map_err(|e| convert(src, &e))
}

const GOOD: &str = "# service\n[server]\nhost = \"local\\thost\"  # inline\nport=8080\n\n/* block\n comment */\ntimeout = 15\ndebug = Yes\n\
[paths.data]\nroots = [\"/a\", \"/b \\\"q\\\"\" , 3]\nempty = \"\"\noffset = -12\n[last]\n";

fn main() {
    for (name, kv) in parse(GOOD).unwrap() {
        println!("[{name}] {kv:#?}");
    }
    let bad = [
        "[server\nport=1", "[a]\nport 80", "[a]\nk = \"open\nz=1", "[a]\nk = [1, 2\n", "[a]\nk = 1 2\n", "[a]\nk = @\n", "stray = 1",
        "[]\n", "[a]\n/* never closed", "[a]\nk = \"bad \\q escape\"", "[a]\nk = 99999999999999999999",
    ];
    let mut failures = 0;
    for src in bad {
        println!("{src:?}");
        match parse(src) {
            Ok(v) => println!("  ok: {v:?}"),
            Err(e) => {
                failures += 1;
                print!("{e}");
            }
        }
    }
    std::process::exit(failures);
}
