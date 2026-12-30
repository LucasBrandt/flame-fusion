use std::any::Any;
use std::fmt;

// Worked out from Ruby's backtrace: see src/places.rs.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Location<'a> {
    file: &'a str,
    line: u32,
    column: u32,
}

#[rb("Rust.here")]
fn here() -> (String, u32, u32);

impl<'a> Location<'a> {
    pub fn caller() -> &'static Location<'static> {
        locate(here())
    }

    pub const fn file(&self) -> &'a str {
        self.file
    }

    pub const fn line(&self) -> u32 {
        self.line
    }

    pub const fn column(&self) -> u32 {
        self.column
    }
}

fn locate(at: (String, u32, u32)) -> Location<'static> {
    Location { file: at.0, line: at.1, column: at.2 }
}

impl fmt::Display for Location<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.file, self.line, self.column)
    }
}

pub struct PanicHookInfo<'a> {
    payload: Box<dyn Any + Send>,
    location: Location<'a>,
}

pub type PanicInfo<'a> = PanicHookInfo<'a>;

impl<'a> PanicHookInfo<'a> {
    pub fn payload(&self) -> &(dyn Any + Send) {
        &*self.payload
    }

    pub fn payload_as_str(&self) -> Option<&str> {
        if let Some(s) = self.payload.downcast_ref::<&str>() {
            Some(s)
        } else if let Some(s) = self.payload.downcast_ref::<String>() {
            Some(s)
        } else {
            None
        }
    }

    pub fn location(&self) -> Option<&Location<'_>> {
        Some(&self.location)
    }
}

impl fmt::Display for PanicHookInfo<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "panicked at {}:", self.location)?;
        if let Some(text) = self.payload_as_str() {
            write!(f, "\n{}", text)?;
        }
        Ok(())
    }
}

impl fmt::Debug for PanicHookInfo<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PanicHookInfo").field("payload", &self.payload).field("location", &self.location).field("can_unwind", &true).field("force_no_backtrace", &false).finish()
    }
}

type Hook = Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static>;

// Ruby keeps the hook twice: as the closure it was, for take_hook, and ready to be called.
#[rb("Rust.set_panic_hook($1, $2)")]
fn install(hook: Hook, call: Box<dyn Fn(Box<dyn Any + Send>, (String, u32, u32))>);
#[rb("Rust.take_panic_hook")]
fn uninstall() -> Option<Hook>;
#[rb("Rust.default_panic_hook($1, $2)")]
fn report(text: &str, at: String);

pub fn set_hook(hook: Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static>) {
    let same = keep(&hook);
    install(hook, Box::new(move |payload: Box<dyn Any + Send>, at: (String, u32, u32)| same(&PanicHookInfo { payload, location: locate(at) })));
}

#[rb("$1")]
fn keep(hook: &Hook) -> Hook;

pub fn take_hook() -> Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static> {
    match uninstall() {
        Some(hook) => hook,
        None => Box::new(|info: &PanicHookInfo| report(info.payload_as_str().unwrap_or("Box<dyn Any>"), info.location.to_string())),
    }
}
