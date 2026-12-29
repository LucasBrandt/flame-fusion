//! Layered errors with #[from] and #[source], printed by walking Error::source().
use std::collections::BTreeMap;
use std::error::Error;
use std::num::{ParseFloatError, ParseIntError};
use thiserror::Error;

#[derive(Debug, Error)]
enum ValueError {
    #[error("not an integer")]
    Int(#[from] ParseIntError),
    #[error("not a number")]
    Float(#[from] ParseFloatError),
    #[error("not a boolean: {0:?}")]
    Bool(String),
    #[error(transparent)]
    Utf8(#[from] std::str::Utf8Error),
}

#[derive(Debug, Error)]
enum ParseError {
    #[error("line {line}: expected `key = value`, found {text:?}")]
    Syntax { line: usize, text: String },
    #[error("line {line}: bad value for `{key}`")]
    Value { line: usize, key: String, source: ValueError },
    #[error("key `{0}` is missing")]
    Missing(&'static str),
}

#[derive(Debug, Error)]
#[error("could not load configuration {name:?}")]
struct LoadError {
    name: String,
    #[source]
    cause: ParseError,
}

#[derive(Debug, Default)]
struct Config {
    threads: u8,
    scale: f64,
    verbose: bool,
    label: String,
}

fn parse_bool(s: &str) -> Result<bool, ValueError> {
    match s {
        "yes" | "true" => Ok(true),
        "no" | "false" => Ok(false),
        other => Err(ValueError::Bool(other.to_string())),
    }
}

fn unescape(s: &str) -> Result<String, ValueError> {
    let bytes: Vec<u8> = s
        .split('%')
        .enumerate()
        .flat_map(|(i, part)| match (i, part.get(..2).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (1.., Some(b)) => [&[b], &part.as_bytes()[2..]].concat(),
            _ => part.as_bytes().to_vec(),
        })
        .collect();
    Ok(std::str::from_utf8(&bytes)?.to_owned())
}

fn parse(text: &str) -> Result<Config, ParseError> {
    let mut config = Config::default();
    let mut seen = BTreeMap::new();
    for (line, raw) in (1..).zip(text.lines()) {
        let (key, value) = raw
            .split_once('=')
            .map(|(k, v)| (k.trim(), v.trim()))
            .ok_or_else(|| ParseError::Syntax { line, text: raw.to_string() })?;
        let result = match key {
            "threads" => value.parse().map(|n| config.threads = n).map_err(ValueError::from),
            "scale" => value.parse().map(|n| config.scale = n).map_err(Into::into),
            "verbose" => parse_bool(value).map(|b| config.verbose = b),
            "label" => unescape(value).map(|s| config.label = s),
            _ => Ok(()),
        };
        result.map_err(|source| ParseError::Value { line, key: key.into(), source })?;
        seen.insert(key, line);
    }
    seen.get("threads").ok_or(ParseError::Missing("threads"))?;
    Ok(config)
}

fn load(name: &str, text: &str) -> Result<Config, LoadError> {
    parse(text).map_err(|cause| LoadError { name: name.to_owned(), cause })
}

fn main() -> Result<(), LoadError> {
    println!("{:?}", load("good", "threads = 4\nscale = 1.5\nverbose = yes\nlabel = caf%C3%A9")?);
    let bad = ["threads = 300", "threads = 1\nscale = big", "threads=1\nverbose=maybe", "scale = 2",
        "threads = 1\noops", "threads=2\nlabel=%FF%FE", "threads = "];
    for (i, text) in bad.iter().enumerate() {
        let err = load(&format!("bad{i}"), text).unwrap_err();
        println!("error: {err}");
        let mut source = err.source();
        let mut depth = 1;
        while let Some(cause) = source {
            println!("{:>width$}caused by: {cause}", "", width = depth * 2);
            depth += 1;
            source = cause.source();
        }
    }
    load("final", "threads = 8\nscale = 1.2.3").map(|c| println!("{c:?}"))
}
