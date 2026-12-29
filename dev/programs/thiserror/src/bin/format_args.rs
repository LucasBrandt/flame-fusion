//! Everything that can be written inside #[error("...")].
use std::fmt::{self, Debug, Display};
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;

const MAX_LEN: usize = 16;

#[derive(Debug, Clone, Copy)]
struct Limits {
    lo: i32,
    hi: i32,
}

fn plural(n: &usize) -> &'static str {
    if *n == 1 { "item" } else { "items" }
}

fn first_char(s: &str) -> char {
    s.chars().next().unwrap_or('?')
}

#[derive(Error, Debug)]
enum FormatError {
    #[error("unit message with {{braces}}")]
    Unit,
    #[error("positional {0} and {1:?}")]
    Tuple(i32, String),
    #[error("named {code:#06x} / {code:>8} / {code:<8}|")]
    Named { code: u32 },
    #[error("{ratio:.2}% of {total:e}")]
    Floats { ratio: f64, total: f64 },
    #[error("too long: {len} > {max}", max = MAX_LEN)]
    ExtraArg { len: usize },
    #[error("{0} not in {lo}..={hi}", lo = .1.lo, hi = .1.hi)]
    NestedTuple(i32, Limits),
    #[error("first letter of {word} is {letter:?}", letter = first_char(.word))]
    Method { word: String },
    #[error("{} {}", .0.len(), plural(&.0.len()))]
    Count(Vec<u8>),
    #[error("cannot open {}", path.display())]
    Path { path: PathBuf },
    #[error("timed out after {0:?}")]
    Timeout(Duration),
    #[error("{0:?} {0:#?}")]
    DebugTwice(Option<u8>),
    #[error("multi\nline \"{type}\"")]
    RawIdent { r#type: &'static str },
    #[error(fmt = write_table)]
    Custom { rows: Vec<(&'static str, i64)>, title: String },
    #[error("[{0:^9}] [{0:*<9}] [{0:->+9}]")]
    Padding(i16),
}

fn write_table(rows: &[(&'static str, i64)], title: &str, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "{title}:")?;
    rows.iter().try_for_each(|(k, v)| write!(f, " {k}={v:+}"))
}

/// Enum-level format shared by the variants that have none of their own.
#[derive(Error, Debug)]
#[error("network failure (retry later)")]
enum Shared {
    Refused,
    Reset(u8),
    #[error("dns lookup for {0} failed")]
    Dns(String),
}

/// Display is written by hand, only the Error impl is derived.
#[derive(Error, Debug)]
struct Manual<T: Debug + Display> {
    inner: T,
}

impl<T: Debug + Display> Display for Manual<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("manual<{}>", self.inner))
    }
}

fn main() {
    let all = vec![
        FormatError::Unit,
        FormatError::Tuple(-3, "a\"b".into()),
        FormatError::Named { code: 255 },
        FormatError::Floats { ratio: 12.3456, total: 1500.0 },
        FormatError::ExtraArg { len: 20 },
        FormatError::NestedTuple(11, Limits { lo: 1, hi: 10 }),
        FormatError::Method { word: "élan".into() },
        FormatError::Count(vec![1]),
        FormatError::Count(vec![]),
        FormatError::Path { path: ["etc", "app.conf"].iter().collect() },
        FormatError::Timeout(Duration::from_millis(1500)),
        FormatError::DebugTwice(Some(1)),
        FormatError::RawIdent { r#type: "struct" },
        FormatError::Custom { rows: vec![("a", 1), ("b", -2)], title: "rows".into() },
        FormatError::Padding(42),
    ];
    for e in &all {
        println!("{e}\n    {e:?}");
    }
    for e in [Shared::Refused, Shared::Reset(3), Shared::Dns("example.org".into())] {
        println!("{e} <- {e:?}");
    }
    println!("[{:>16}] [{:.6}]", Manual { inner: 7 }, Manual { inner: "text" });
    let boxed: Box<dyn std::error::Error + Send + Sync> = Manual { inner: 'c' }.into();
    println!("{boxed} source={}", boxed.source().is_some());
}
