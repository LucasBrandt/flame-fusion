//! An opaque public error wrapping a private enum, and #[error(transparent)].
use std::error::Error as _;
use std::io;
use std::process::ExitCode;
use thiserror::Error;

mod archive {
    use super::*;

    /// Public, opaque: callers cannot match on the representation.
    #[derive(Error, Debug)]
    #[error(transparent)]
    pub struct ArchiveError(#[from] Repr);

    #[derive(Error, Debug)]
    enum Repr {
        #[error("truncated header: need {need} bytes, have {have}")]
        Truncated { need: usize, have: usize },
        #[error("bad magic {found:02x?}, expected {:02x?}", MAGIC)]
        Magic { found: [u8; 4] },
        #[error("i/o failure while reading {section}")]
        Io { section: &'static str, #[source] err: io::Error },
        #[error(transparent)]
        Other(Box<dyn std::error::Error + Send + Sync>),
    }

    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub enum Kind { Corrupt, Io, Other }

    const MAGIC: [u8; 4] = *b"ARC\x01";

    impl ArchiveError {
        pub fn kind(&self) -> Kind {
            match &self.0 {
                Repr::Truncated { .. } | Repr::Magic { .. } => Kind::Corrupt,
                Repr::Io { .. } => Kind::Io,
                Repr::Other(_) => Kind::Other,
            }
        }
    }

    pub fn open(mut input: impl io::Read) -> Result<Vec<String>, ArchiveError> {
        let mut data = Vec::new();
        input.read_to_end(&mut data).map_err(|err| Repr::Io { section: "header", err })?;
        let Some((magic, body)) = data.split_first_chunk::<4>() else {
            return Err(Repr::Truncated { need: 4, have: data.len() }.into());
        };
        if *magic != MAGIC {
            Err(Repr::Magic { found: *magic })?;
        }
        body.split(|b| *b == 0)
            .map(|name| String::from_utf8(name.to_vec()).map_err(|e| Repr::Other(e.into()).into()))
            .collect()
    }
}

struct Failing;

impl io::Read for Failing {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::ConnectionReset, "peer went away"))
    }
}

#[derive(Debug, Error)]
enum AppError {
    #[error(transparent)]
    Archive(#[from] archive::ArchiveError),
    #[error("write failed: {0}")]
    Output(#[from] io::Error),
    #[error("archive is empty")]
    Empty,
}

fn run(input: Box<dyn io::Read>, out: &mut dyn io::Write) -> Result<usize, AppError> {
    let names = archive::open(input)?;
    let names: Vec<_> = names.iter().filter(|n| !n.is_empty()).collect();
    if names.is_empty() {
        return Err(AppError::Empty);
    }
    for name in &names {
        writeln!(out, "  entry {name}")?;
    }
    Ok(names.len())
}

fn main() -> ExitCode {
    let inputs: Vec<(&str, Box<dyn io::Read>)> = vec![
        ("good", Box::new(&b"ARC\x01a.txt\0b/c.txt"[..])), ("short", Box::new(&b"AR"[..])),
        ("magic", Box::new(&b"PK\x03\x04rest"[..])), ("reset", Box::new(Failing)),
        ("utf8", Box::new(&b"ARC\x01ok\0\xff\xfe"[..])), ("empty", Box::new(&b"ARC\x01"[..])),
    ];
    let mut code = 0;
    for (name, input) in inputs {
        match run(input, &mut io::stdout()) {
            Ok(n) => println!("{name}: {n} entries"),
            Err(e) => {
                let kind = if let AppError::Archive(a) = &e { Some(a.kind()) } else { None };
                println!("{name}: {e}\n  kind={kind:?} source={:?}", e.source().map(|s| s.to_string()));
                eprintln!("{e:?}");
                code = code * 2 + 1;
            }
        }
    }
    println!("{}", run(Box::new(&b"ARC\x01x"[..]), &mut &mut [0u8; 3][..]).unwrap_err());
    ExitCode::from(code)
}
