use std::env;
use std::fmt;

type Symbol = (String, Option<String>, u32, u32);

pub struct Backtrace {
    status: BacktraceStatus,
    frames: Option<Box<dyn Fn() -> Vec<Symbol> + Send + Sync>>, // looked up when they are printed
}

#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum BacktraceStatus {
    Unsupported,
    Disabled,
    Captured,
}

#[rb("Rust::Sys.frames")]
fn frames() -> Box<dyn Fn() -> Vec<Symbol> + Send + Sync>;

#[rb("Rust::Sys.frames_text($1, $2)")]
fn text_of(list: Vec<Symbol>, full: bool) -> String;

impl Backtrace {
    pub fn capture() -> Backtrace {
        let wanted = match env::var("RUST_LIB_BACKTRACE") {
            Ok(s) => s != "0",
            Err(_) => match env::var("RUST_BACKTRACE") {
                Ok(s) => s != "0",
                Err(_) => false,
            },
        };
        if wanted { Backtrace::force_capture() } else { Backtrace::disabled() }
    }

    pub fn force_capture() -> Backtrace {
        Backtrace { status: BacktraceStatus::Captured, frames: Some(frames()) }
    }

    pub const fn disabled() -> Backtrace {
        Backtrace { status: BacktraceStatus::Disabled, frames: None }
    }

    pub fn status(&self) -> BacktraceStatus {
        match self.status {
            BacktraceStatus::Unsupported => BacktraceStatus::Unsupported,
            BacktraceStatus::Disabled => BacktraceStatus::Disabled,
            BacktraceStatus::Captured => BacktraceStatus::Captured,
        }
    }
}

struct Frame(Symbol);

impl fmt::Debug for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{ fn: \"{}\"", (self.0).0)?;
        if let Some(file) = &(self.0).1 {
            write!(f, ", file: \"{}\", line: {}", file, (self.0).2)?;
        }
        f.write_str(" }")
    }
}

impl fmt::Debug for Backtrace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(frames) = &self.frames else { return f.write_str("<disabled>") };
        f.write_str("Backtrace ")?;
        f.debug_list().entries(frames().into_iter().map(Frame)).finish()
    }
}

impl fmt::Display for Backtrace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.frames {
            Some(frames) => f.write_str(&text_of(frames(), f.alternate())),
            None => f.write_str("disabled backtrace"),
        }
    }
}
