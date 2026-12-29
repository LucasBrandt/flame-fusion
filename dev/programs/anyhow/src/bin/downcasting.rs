//! Recovering concrete error types: is, downcast, downcast_ref, downcast_mut.
use anyhow::{Context, Error, Result};
use std::fmt;
use std::io;
use std::num::ParseIntError;
use thiserror::Error as ThisError;

#[derive(Debug, ThisError, PartialEq)]
enum HttpError {
    #[error("status {0}")]
    Status(u16),
    #[error("too many redirects (last: {location})")]
    Redirects { location: String },
    #[error("rate limited, retry in {retry_after}s")]
    RateLimited { retry_after: u32 },
}

/// A context value that is itself meaningful and can be looked up later.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RequestId(u32);

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "request #{}", self.0)
    }
}

fn fetch(id: u32) -> Result<String> {
    let result: Result<String> = match id {
        0 => Ok("body".to_string()),
        1 => Err(HttpError::Status(503).into()),
        2 => Err(HttpError::Redirects { location: "/loop".into() }.into()),
        3 => Err(HttpError::RateLimited { retry_after: 30 }).context("throttled"),
        4 => Err(io::Error::new(io::ErrorKind::TimedOut, "socket timeout")).context("connecting"),
        5 => "12x".parse::<u32>().map(|n| n.to_string()).map_err(Error::from),
        _ => Err(Error::msg("plain message")),
    };
    result.context(RequestId(id))
}

fn classify(err: &Error) -> String {
    if let Some(http) = err.downcast_ref::<HttpError>() {
        return match http {
            HttpError::Status(code @ 500..) => format!("server error {code}"),
            HttpError::Status(code) => format!("client error {code}"),
            HttpError::RateLimited { retry_after } => format!("wait {retry_after}"),
            other => format!("http: {other}"),
        };
    }
    if let Some(e) = err.downcast_ref::<io::Error>() {
        return format!("io {:?}", e.kind());
    }
    for cause in err.chain() {
        if cause.is::<ParseIntError>() {
            return format!("number problem: {cause}");
        }
    }
    "unclassified".to_string()
}

fn main() {
    for id in 0..=6 {
        match fetch(id) {
            Ok(body) => println!("{id}: ok {body}"),
            Err(e) => {
                let ctx = e.downcast_ref::<RequestId>().copied();
                println!("{id}: {} | {e:#} | ctx={ctx:?} http={}", classify(&e), e.is::<HttpError>());
            }
        }
    }

    let mut err = fetch(3).unwrap_err();
    if let Some(HttpError::RateLimited { retry_after }) = err.downcast_mut() {
        *retry_after *= 2;
    }
    println!("{err:#}");
    match err.downcast::<HttpError>() {
        Ok(e) => println!("owned: {e:?} {}", e == HttpError::RateLimited { retry_after: 60 }),
        Err(e) => println!("still anyhow: {e}"),
    }
    let err = fetch(4).unwrap_err().downcast::<HttpError>().unwrap_err();
    println!("not http: {err}");
    println!("as id: {:?}", err.downcast::<RequestId>().unwrap());

    println!("{:?}", Error::msg("static").downcast_ref::<&str>());
    println!("{:?}", Error::msg(String::from("owned")).downcast::<String>().unwrap());
    let boxed: Box<dyn std::error::Error + Send + Sync> = fetch(2).unwrap_err().into();
    println!("boxed: {boxed}, source: {}", boxed.source().unwrap());
    let wrapped = Error::from_boxed(boxed).context("again");
    println!("{wrapped:#} ({} links)", wrapped.chain().count());

    let status = fetch(1).unwrap_err().downcast::<HttpError>().unwrap();
    if let HttpError::Status(code) = status {
        std::process::exit((code % 256) as i32);
    }
}
