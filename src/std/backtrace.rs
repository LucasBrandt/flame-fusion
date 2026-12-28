use std::env;
use std::fmt;

// The frames are Ruby's. std promises nothing about their names or number either.
pub struct Backtrace {
    status: BacktraceStatus,
    frames: Vec<(String, String)>,
}

#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum BacktraceStatus {
    Unsupported,
    Disabled,
    Captured,
}

#[rb("Rust::Sys.frames")]
fn frames() -> Vec<(String, String)>;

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
        Backtrace { status: BacktraceStatus::Captured, frames: frames() }
    }

    pub const fn disabled() -> Backtrace {
        Backtrace { status: BacktraceStatus::Disabled, frames: Vec::new() }
    }

    pub fn status(&self) -> BacktraceStatus {
        match self.status {
            BacktraceStatus::Unsupported => BacktraceStatus::Unsupported,
            BacktraceStatus::Disabled => BacktraceStatus::Disabled,
            BacktraceStatus::Captured => BacktraceStatus::Captured,
        }
    }
}

impl fmt::Debug for Backtrace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.status != BacktraceStatus::Captured {
            return f.write_str("<disabled>");
        }
        f.write_str("Backtrace [")?;
        for (i, (name, at)) in self.frames.iter().enumerate() {
            write!(f, "{}{{ fn: {:?}, at: {:?} }}", if i == 0 { "" } else { ", " }, name, at)?;
        }
        f.write_str("]")
    }
}

impl fmt::Display for Backtrace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.status != BacktraceStatus::Captured {
            return f.write_str("disabled backtrace");
        }
        for (i, (name, at)) in self.frames.iter().enumerate() {
            writeln!(f, "{:>4}: {}\n             at {}", i, name, at)?;
        }
        Ok(())
    }
}
