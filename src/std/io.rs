use std::error;
use std::fmt;
use std::ops::{Deref, DerefMut};

pub mod prelude {
    pub use super::{BufRead, Read, Seek, Write};
}

const DEFAULT_BUF_SIZE: usize = 8 * 1024;

// ---- errors ----

pub type Result<T> = std::result::Result<T, Error>;

pub struct Error {
    repr: Repr,
}

enum Repr {
    Os(i32),
    Simple(ErrorKind),
    SimpleMessage(ErrorKind, &'static str),
    Custom(ErrorKind, Box<dyn error::Error + Send + Sync>),
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ErrorKind {
    NotFound,
    PermissionDenied,
    ConnectionRefused,
    ConnectionReset,
    HostUnreachable,
    NetworkUnreachable,
    ConnectionAborted,
    NotConnected,
    AddrInUse,
    AddrNotAvailable,
    NetworkDown,
    BrokenPipe,
    AlreadyExists,
    WouldBlock,
    NotADirectory,
    IsADirectory,
    DirectoryNotEmpty,
    ReadOnlyFilesystem,
    FilesystemLoop,
    StaleNetworkFileHandle,
    InvalidInput,
    InvalidData,
    TimedOut,
    WriteZero,
    StorageFull,
    NotSeekable,
    QuotaExceeded,
    FileTooLarge,
    ResourceBusy,
    ExecutableFileBusy,
    Deadlock,
    CrossesDevices,
    TooManyLinks,
    InvalidFilename,
    ArgumentListTooLong,
    Interrupted,
    Unsupported,
    UnexpectedEof,
    OutOfMemory,
    InProgress,
    TooManyOpenFiles,
    InputOutputError,
    Other,
    Uncategorized,
}

impl ErrorKind {
    fn description(&self) -> &'static str {
        match *self {
            ErrorKind::NotFound => "entity not found",
            ErrorKind::PermissionDenied => "permission denied",
            ErrorKind::ConnectionRefused => "connection refused",
            ErrorKind::ConnectionReset => "connection reset",
            ErrorKind::HostUnreachable => "host unreachable",
            ErrorKind::NetworkUnreachable => "network unreachable",
            ErrorKind::ConnectionAborted => "connection aborted",
            ErrorKind::NotConnected => "not connected",
            ErrorKind::AddrInUse => "address in use",
            ErrorKind::AddrNotAvailable => "address not available",
            ErrorKind::NetworkDown => "network down",
            ErrorKind::BrokenPipe => "broken pipe",
            ErrorKind::AlreadyExists => "entity already exists",
            ErrorKind::WouldBlock => "operation would block",
            ErrorKind::NotADirectory => "not a directory",
            ErrorKind::IsADirectory => "is a directory",
            ErrorKind::DirectoryNotEmpty => "directory not empty",
            ErrorKind::ReadOnlyFilesystem => "read-only filesystem or storage medium",
            ErrorKind::FilesystemLoop => "filesystem loop or indirection limit (e.g. symlink loop)",
            ErrorKind::StaleNetworkFileHandle => "stale network file handle",
            ErrorKind::InvalidInput => "invalid input parameter",
            ErrorKind::InvalidData => "invalid data",
            ErrorKind::TimedOut => "timed out",
            ErrorKind::WriteZero => "write zero",
            ErrorKind::StorageFull => "no storage space",
            ErrorKind::NotSeekable => "seek on unseekable file",
            ErrorKind::QuotaExceeded => "quota exceeded",
            ErrorKind::FileTooLarge => "file too large",
            ErrorKind::ResourceBusy => "resource busy",
            ErrorKind::ExecutableFileBusy => "executable file busy",
            ErrorKind::Deadlock => "deadlock",
            ErrorKind::CrossesDevices => "cross-device link or rename",
            ErrorKind::TooManyLinks => "too many links",
            ErrorKind::InvalidFilename => "invalid filename",
            ErrorKind::ArgumentListTooLong => "argument list too long",
            ErrorKind::Interrupted => "operation interrupted",
            ErrorKind::Unsupported => "unsupported",
            ErrorKind::UnexpectedEof => "unexpected end of file",
            ErrorKind::OutOfMemory => "out of memory",
            ErrorKind::InProgress => "in progress",
            ErrorKind::TooManyOpenFiles => "too many open files",
            ErrorKind::InputOutputError => "input/output error",
            ErrorKind::Other => "other error",
            ErrorKind::Uncategorized => "uncategorized error",
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.description())
    }
}

#[rb("Rust::Sys.error_kind($1)")]
fn decode_error_kind(code: i32) -> ErrorKind;
#[rb("Rust::Sys.strerror($1)")]
fn os_error_text(code: i32) -> String;
#[rb("Rust::Sys.errno")]
fn errno() -> i32;

// What runtime/os.rb answers: the value, or the errno.
pub fn check<T>(r: std::result::Result<T, i32>) -> Result<T> {
    r.map_err(|code| match code {
        -1 => plain_error(ErrorKind::InvalidInput, "file name contained an unexpected NUL byte"),
        _ => Error::from_raw_os_error(code),
    })
}

// An open file, pipe or socket: a Ruby IO, used without its buffers.
pub struct Handle;

#[rb("Rust::Sys.read($1, $2)")]
fn read(h: &Handle, n: usize) -> std::result::Result<Vec<u8>, i32>;
#[rb("Rust::Sys.write($1, $2)")]
fn write(h: &Handle, bytes: &[u8]) -> std::result::Result<usize, i32>;
#[rb("Rust::Sys.read_rest($1)")]
fn read_all(h: &Handle) -> std::result::Result<Vec<u8>, i32>;
#[rb("Rust::Sys.close($1)")]
pub fn close(h: &Handle);
#[rb("Rust::Sys.duplicate($1)")]
pub fn duplicate(h: &Handle) -> std::result::Result<Handle, i32>;

pub fn read_into(h: &Handle, buf: &mut [u8]) -> Result<usize> {
    let bytes = check(read(h, buf.len()))?;
    buf[..bytes.len()].copy_from_slice(&bytes);
    Ok(bytes.len())
}

pub fn write_from(h: &Handle, buf: &[u8]) -> Result<usize> {
    check(write(h, buf))
}

pub fn read_rest(h: &Handle, buf: &mut Vec<u8>) -> Result<usize> {
    let bytes = check(read_all(h))?;
    buf.extend_from_slice(&bytes);
    Ok(bytes.len())
}

pub const fn plain_error(kind: ErrorKind, message: &'static str) -> Error {
    Error { repr: Repr::SimpleMessage(kind, message) }
}

impl Error {
    pub fn new<E: Into<Box<dyn error::Error + Send + Sync>>>(kind: ErrorKind, error: E) -> Error {
        Error { repr: Repr::Custom(kind, error.into()) }
    }

    pub fn other<E: Into<Box<dyn error::Error + Send + Sync>>>(error: E) -> Error {
        Error { repr: Repr::Custom(ErrorKind::Other, error.into()) }
    }

    pub fn from_raw_os_error(code: i32) -> Error {
        Error { repr: Repr::Os(code) }
    }

    pub fn last_os_error() -> Error {
        Error::from_raw_os_error(errno())
    }

    pub fn raw_os_error(&self) -> Option<i32> {
        match &self.repr {
            Repr::Os(code) => Some(*code),
            _ => None,
        }
    }

    pub fn kind(&self) -> ErrorKind {
        match &self.repr {
            Repr::Os(code) => decode_error_kind(*code),
            Repr::Simple(kind) => *kind,
            Repr::SimpleMessage(kind, _) => *kind,
            Repr::Custom(kind, _) => *kind,
        }
    }

    pub(crate) fn is_interrupted(&self) -> bool {
        self.kind() == ErrorKind::Interrupted
    }

    pub fn get_ref(&self) -> Option<&(dyn error::Error + Send + Sync + 'static)> {
        match &self.repr {
            Repr::Custom(_, e) => Some(&**e),
            _ => None,
        }
    }

    pub fn get_mut(&mut self) -> Option<&mut (dyn error::Error + Send + Sync + 'static)> {
        match &mut self.repr {
            Repr::Custom(_, e) => Some(&mut **e),
            _ => None,
        }
    }

    pub fn downcast<E: error::Error + Send + Sync + 'static>(self) -> std::result::Result<E, Error> {
        match self.repr {
            Repr::Custom(kind, e) => match e.downcast::<E>() {
                Ok(e) => Ok(*e),
                Err(e) => Err(Error { repr: Repr::Custom(kind, e) }),
            },
            repr => Err(Error { repr }),
        }
    }

    pub fn into_inner(self) -> Option<Box<dyn error::Error + Send + Sync>> {
        match self.repr {
            Repr::Custom(_, e) => Some(e),
            _ => None,
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.repr {
            Repr::Os(code) => f.debug_struct("Os").field("code", code).field("kind", &decode_error_kind(*code)).field("message", &os_error_text(*code)).finish(),
            Repr::Custom(kind, e) => f.debug_struct("Custom").field("kind", kind).field("error", e).finish(),
            Repr::Simple(kind) => f.debug_tuple("Kind").field(kind).finish(),
            Repr::SimpleMessage(kind, message) => f.debug_struct("Error").field("kind", kind).field("message", message).finish(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.repr {
            Repr::Os(code) => write!(f, "{} (os error {})", os_error_text(*code), code),
            Repr::Custom(_, e) => fmt::Display::fmt(e, f),
            Repr::Simple(kind) => f.write_str(kind.description()),
            Repr::SimpleMessage(_, message) => fmt::Display::fmt(message, f),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match &self.repr {
            Repr::Custom(_, e) => e.source(),
            _ => None,
        }
    }
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Error {
        Error { repr: Repr::Simple(kind) }
    }
}

impl From<TryReserveError> for Error {
    fn from(_: TryReserveError) -> Error {
        ErrorKind::OutOfMemory.into()
    }
}

// ---- Read ----

// A `usize` that stands for the capacity a real Vec would have here.
#[rb("Rust.capacity($1, 1)")]
fn capacity_of(buf: &mut Vec<u8>) -> usize;
#[rb("Rust.reserve($1, $2, 1)")]
fn reserve(buf: &mut Vec<u8>, n: usize);
#[rb("Rust.reserve_exact($1, $2, 1)")]
fn reserve_exact(buf: &mut Vec<u8>, n: usize);
#[rb("Rust.capacity($1, 1)")]
fn room_of(buf: &mut String) -> usize;
#[rb("Rust.reserve_exact($1, $2, 1)")]
fn make_room(buf: &mut String, n: usize);
#[rb("Rust::Sys.utf8_bytes($1)")]
fn text_of(bytes: &[u8]) -> Option<String>;
#[rb("Rust::Sys.index($1, $2)")]
fn memchr(byte: u8, bytes: &[u8]) -> Option<usize>;
#[rb("$1.rindex($2)&.then { |i| Some[i] } || None")]
fn memrchr(bytes: &[u8], byte: u8) -> Option<usize>;

fn read_by_parts<R: Read + ?Sized>(r: &mut R, buf: &mut Vec<u8>) -> Result<usize> {
    // The sizes of these reads are the ones std would ask for.
    let start = buf.len();
    let first_cap = capacity_of(buf);
    let mut max = DEFAULT_BUF_SIZE;
    let mut cap = first_cap;
    let mut probed = false;
    let mut ready = start; // up to where a longer read has been already
    loop {
        if cap - buf.len() < 32 && (cap == first_cap || !probed) {
            let mut probe = [0u8; 32];
            let n = loop {
                match r.read(&mut probe) {
                    Ok(n) => break n,
                    Err(e) if e.is_interrupted() => {}
                    Err(e) => return Err(e),
                }
            };
            probed = true;
            if n == 0 {
                return Ok(buf.len() - start);
            }
            buf.extend_from_slice(&probe[..n]);
            cap = capacity_of(buf);
            ready = buf.len();
            continue;
        }
        probed = true;
        if cap - buf.len() < 32 {
            reserve(buf, 32);
            cap = capacity_of(buf);
            ready = buf.len();
        }
        let ask = if ready > buf.len() + 32 { ready - buf.len() } else { max.min(cap - buf.len()) };
        ready = buf.len() + ask;
        let mut chunk = vec![0u8; ask];
        let n = loop {
            match r.read(&mut chunk) {
                Ok(n) => break n,
                Err(e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        };
        if n == 0 {
            return Ok(buf.len() - start);
        }
        buf.extend_from_slice(&chunk[..n]);
        if n == max {
            max = max.saturating_mul(2);
        }
    }
}

// What `read` puts into a Vec that has the bytes and the room of `buf` in it, for as far as it is text.
pub fn append_to_string<F: FnOnce(&mut Vec<u8>) -> Result<usize>>(buf: &mut String, read: F) -> Result<usize> {
    let room = room_of(buf);
    let mut bytes = Vec::new();
    if room > 0 {
        reserve_exact(&mut bytes, room);
        bytes.extend_from_slice(buf.as_bytes());
    }
    let r = read(&mut bytes);
    let text = match text_of(&bytes[buf.len()..]) {
        Some(s) => s,
        None => return Err(match r {
            Err(e) => e,
            Ok(_) => not_utf8(),
        }),
    };
    let now = capacity_of(&mut bytes);
    if now > room {
        make_room(buf, now - buf.len());
    }
    buf.push_str(&text);
    r
}

pub fn not_utf8() -> Error {
    plain_error(ErrorKind::InvalidData, "stream did not contain valid UTF-8")
}

// What readv and writev come to: one buffer after another, as if they were one.
pub fn read_each<R: Read>(r: &mut R, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
    let mut all = vec![0; bufs.iter().map(|b| b.len()).sum()];
    let n = r.read(&mut all)?;
    let mut rest = &all[..n];
    for b in bufs {
        let k = rest.len().min(b.len());
        b[..k].copy_from_slice(&rest[..k]);
        rest = &rest[k..];
    }
    Ok(n)
}

pub fn write_each<W: Write>(w: &mut W, bufs: &[IoSlice<'_>]) -> Result<usize> {
    let mut n = 0;
    for b in bufs {
        let k = w.write(b)?;
        n += k;
        if k < b.len() {
            break;
        }
    }
    Ok(n)
}

pub trait Read {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize>;

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        for b in bufs.iter_mut() {
            if !b.is_empty() {
                return self.read(b);
            }
        }
        self.read(&mut [])
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        read_by_parts(self, buf)
    }

    // (Not by way of `self.read_to_end`, which may be the program's own.)
    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        append_to_string(buf, |b| read_by_parts(self, b))
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
        let mut at = 0;
        while at < buf.len() {
            match self.read(&mut buf[at..]) {
                Ok(0) => break,
                Ok(n) => at += n,
                Err(e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        }
        if at < buf.len() { Err(plain_error(ErrorKind::UnexpectedEof, "failed to fill whole buffer")) } else { Ok(()) }
    }

    fn by_ref(&mut self) -> &mut Self where Self: Sized {
        self
    }

    // How many bytes are left, as far as that can be known: std's private trait SizeHint.
    fn bytes_left(&self) -> (usize, Option<usize>) {
        (0, None)
    }

    fn bytes(self) -> Bytes<Self> {
        Bytes { inner: self }
    }

    fn chain<R: Read>(self, next: R) -> Chain<Self, R> {
        Chain { first: self, second: next, done_first: false }
    }

    fn take(self, limit: u64) -> Take<Self> {
        Take { inner: self, len: limit, limit }
    }
}

pub fn read_to_string<R: Read>(reader: R) -> Result<String> {
    let mut reader = reader;
    let mut buf = String::new();
    reader.read_to_string(&mut buf)?;
    Ok(buf)
}

#[derive(Debug)]
pub struct Bytes<R> {
    inner: R,
}

impl<R: Read> Iterator for Bytes<R> {
    type Item = Result<u8>;
    fn next(&mut self) -> Option<Result<u8>> {
        let mut byte = [0u8];
        loop {
            return match self.inner.read(&mut byte) {
                Ok(0) => None,
                Ok(_) => Some(Ok(byte[0])),
                Err(e) if e.is_interrupted() => continue,
                Err(e) => Some(Err(e)),
            };
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.bytes_left()
    }
}

#[derive(Debug)]
pub struct Chain<T, U> {
    first: T,
    second: U,
    done_first: bool,
}

impl<T, U> Chain<T, U> {
    pub fn into_inner(self) -> (T, U) {
        (self.first, self.second)
    }

    pub fn get_ref(&self) -> (&T, &U) {
        (&self.first, &self.second)
    }

    pub fn get_mut(&mut self) -> (&mut T, &mut U) {
        (&mut self.first, &mut self.second)
    }
}

impl<T: Read, U: Read> Read for Chain<T, U> {
    fn bytes_left(&self) -> (usize, Option<usize>) {
        let (a, b) = (self.first.bytes_left(), self.second.bytes_left());
        let most = match (a.1, b.1) {
            (Some(x), Some(y)) => x.checked_add(y),
            _ => None,
        };
        (a.0 + b.0, most)
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        if !self.done_first {
            match self.first.read(buf)? {
                0 if !buf.is_empty() => self.done_first = true,
                n => return Ok(n),
            }
        }
        self.second.read(buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        if !self.done_first {
            let n = self.first.read_vectored(bufs)?;
            if n > 0 || bufs.iter().all(|b| b.is_empty()) {
                return Ok(n);
            }
            self.done_first = true;
        }
        self.second.read_vectored(bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let mut read = 0;
        if !self.done_first {
            read += self.first.read_to_end(buf)?;
            self.done_first = true;
        }
        read += self.second.read_to_end(buf)?;
        Ok(read)
    }
}

impl<T: BufRead, U: BufRead> BufRead for Chain<T, U> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        if !self.done_first {
            let buf = self.first.fill_buf()?;
            if !buf.is_empty() {
                return Ok(buf);
            }
            self.done_first = true;
        }
        self.second.fill_buf()
    }

    fn consume(&mut self, amt: usize) {
        if !self.done_first { self.first.consume(amt) } else { self.second.consume(amt) }
    }
}

#[derive(Debug)]
pub struct Take<T> {
    inner: T,
    len: u64,
    limit: u64,
}

impl<T> Take<T> {
    pub fn limit(&self) -> u64 {
        self.limit
    }

    pub fn position(&self) -> u64 {
        self.len - self.limit
    }

    pub fn set_limit(&mut self, limit: u64) {
        self.len = limit;
        self.limit = limit;
    }

    pub fn into_inner(self) -> T {
        self.inner
    }

    pub fn get_ref(&self) -> &T {
        &self.inner
    }

    pub fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

impl<T: Read> Read for Take<T> {
    fn bytes_left(&self) -> (usize, Option<usize>) {
        let (least, most) = self.inner.bytes_left();
        let most = most.map_or(self.limit, |n| (n as u64).min(self.limit));
        ((least as u64).min(self.limit) as usize, Some(most as usize))
    }

    #[at("alloc/src/io/util.rs:244:9")]
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        if self.limit == 0 {
            return Ok(0);
        }
        let max = (buf.len() as u64).min(self.limit) as usize;
        let n = self.inner.read(&mut buf[..max])?;
        assert!(n as u64 <= self.limit, "number of read bytes exceeds limit");
        self.limit -= n as u64;
        Ok(n)
    }
}

impl<T: BufRead> BufRead for Take<T> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        if self.limit == 0 {
            return Ok(&[]);
        }
        let buf = self.inner.fill_buf()?;
        let cap = (buf.len() as u64).min(self.limit) as usize;
        Ok(&buf[..cap])
    }

    fn consume(&mut self, amt: usize) {
        let amt = (amt as u64).min(self.limit) as usize;
        self.limit -= amt as u64;
        self.inner.consume(amt);
    }
}

impl<T: Seek> Seek for Take<T> {
    fn seek(&mut self, pos: SeekFrom) -> Result<u64> {
        let new_position = match pos {
            SeekFrom::Start(v) => Some(v),
            SeekFrom::Current(v) => self.position().checked_add_signed(v),
            SeekFrom::End(v) => self.len.checked_add_signed(v),
        };
        let new_position = match new_position {
            Some(v) if v <= self.len => v,
            _ => return Err(ErrorKind::InvalidInput.into()),
        };
        while new_position != self.position() {
            let offset = new_position as i128 - self.position() as i128;
            let offset = offset.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
            self.inner.seek_relative(offset)?;
            self.limit = (self.limit as i128 - offset as i128) as u64;
        }
        Ok(new_position)
    }

    fn stream_position(&mut self) -> Result<u64> {
        Ok(self.position())
    }
}

// ---- BufRead ----

fn read_up_to<R: BufRead + ?Sized>(r: &mut R, byte: u8, buf: &mut Vec<u8>) -> Result<usize> {
    let mut read = 0;
    loop {
        let (done, used) = {
            let available = match r.fill_buf() {
                Ok(b) => b,
                Err(e) if e.is_interrupted() => continue,
                Err(e) => return Err(e),
            };
            match memchr(byte, available) {
                Some(i) => {
                    buf.extend_from_slice(&available[..i + 1]);
                    (true, i + 1)
                }
                None => {
                    buf.extend_from_slice(available);
                    (false, available.len())
                }
            }
        };
        r.consume(used);
        read += used;
        if done || used == 0 {
            return Ok(read);
        }
    }
}

pub trait BufRead: Read {
    fn fill_buf(&mut self) -> Result<&[u8]>;
    fn consume(&mut self, amount: usize);

    fn read_until(&mut self, byte: u8, buf: &mut Vec<u8>) -> Result<usize> {
        read_up_to(self, byte, buf)
    }

    fn skip_until(&mut self, byte: u8) -> Result<usize> {
        read_up_to(self, byte, &mut Vec::new())
    }

    fn read_line(&mut self, buf: &mut String) -> Result<usize> {
        let mut bytes = Vec::new();
        let r = read_up_to(self, b'\n', &mut bytes);
        match text_of(&bytes) {
            Some(s) => {
                buf.push_str(&s);
                r
            }
            None => Err(match r {
                Err(e) => e,
                Ok(_) => not_utf8(),
            }),
        }
    }

    fn split(self, byte: u8) -> Split<Self> {
        Split { buf: self, delim: byte }
    }

    fn lines(self) -> Lines<Self> {
        Lines { buf: self }
    }
}

#[derive(Debug)]
pub struct Split<B> {
    buf: B,
    delim: u8,
}

impl<B: BufRead> Iterator for Split<B> {
    type Item = Result<Vec<u8>>;
    fn next(&mut self) -> Option<Result<Vec<u8>>> {
        let mut buf = Vec::new();
        match self.buf.read_until(self.delim, &mut buf) {
            Ok(0) => None,
            Ok(_) => {
                if buf[buf.len() - 1] == self.delim {
                    buf.pop();
                }
                Some(Ok(buf))
            }
            Err(e) => Some(Err(e)),
        }
    }
}

#[derive(Debug)]
pub struct Lines<B> {
    buf: B,
}

impl<B: BufRead> Iterator for Lines<B> {
    type Item = Result<String>;
    fn next(&mut self) -> Option<Result<String>> {
        let mut buf = String::new();
        match self.buf.read_line(&mut buf) {
            Ok(0) => None,
            Ok(_) => {
                if buf.ends_with('\n') {
                    buf.pop();
                    if buf.ends_with('\r') {
                        buf.pop();
                    }
                }
                Some(Ok(buf))
            }
            Err(e) => Some(Err(e)),
        }
    }
}

// ---- Write ----

// Calls back with each piece of text, until one is refused.
#[rb("$1.deliver")]
fn deliver<F: Fn(&str, bool) -> std::result::Result<(), FmtError>>(args: fmt::Arguments<'_>, f: F) -> std::result::Result<(), FmtError>;
// The text in one go, if there is room for it and nobody can tell.
#[rb("Rust::Sys.at_once($1, $2)")]
fn at_once(args: &fmt::Arguments<'_>, room: usize) -> Option<String>;

pub trait Write {
    fn write(&mut self, buf: &[u8]) -> Result<usize>;
    fn flush(&mut self) -> Result<()>;

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        for b in bufs {
            if !b.is_empty() {
                return self.write(b);
            }
        }
        self.write(&[])
    }

    fn is_write_vectored(&self) -> bool {
        false
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        let mut at = 0;
        while at < buf.len() {
            match self.write(&buf[at..]) {
                Ok(0) => return Err(plain_error(ErrorKind::WriteZero, "failed to write whole buffer")),
                Ok(n) => at += n,
                Err(e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_fmt_pieces(args)
    }

    // Not std's: what write_fmt does there, for the writers here that take a shorter way.
    #[at("core/src/io/write.rs:411:17")]
    fn write_fmt_pieces(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        let mut result = Ok(());
        let done = deliver(args, |s: &str, _: bool| match self.write_all(s.as_bytes()) {
            Ok(()) => Ok(()),
            Err(e) => {
                result = Err(e);
                Err(FmtError)
            }
        });
        if done.is_err() && result.is_ok() {
            panic!("a formatting trait implementation returned an error when the underlying stream did not");
        }
        result
    }

    fn by_ref(&mut self) -> &mut Self where Self: Sized {
        self
    }
}

// ---- Seek ----

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum SeekFrom {
    Start(u64),
    End(i64),
    Current(i64),
}

pub trait Seek {
    fn seek(&mut self, pos: SeekFrom) -> Result<u64>;

    fn rewind(&mut self) -> Result<()> {
        self.seek(SeekFrom::Start(0))?;
        Ok(())
    }

    fn stream_position(&mut self) -> Result<u64> {
        self.seek(SeekFrom::Current(0))
    }

    fn seek_relative(&mut self, offset: i64) -> Result<()> {
        self.seek(SeekFrom::Current(offset))?;
        Ok(())
    }
}

// ---- slices, vectors and friends ----

impl Read for &[u8] {
    fn bytes_left(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let n = buf.len().min(self.len());
        buf[..n].copy_from_slice(&self[..n]);
        *self = &self[n..];
        Ok(n)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        let mut n = 0;
        for b in bufs {
            n += self.read(b)?;
            if self.is_empty() {
                break;
            }
        }
        Ok(n)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
        if buf.len() > self.len() {
            *self = &[];
            return Err(plain_error(ErrorKind::UnexpectedEof, "failed to fill whole buffer"));
        }
        self.read(buf)?;
        Ok(())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let n = self.len();
        buf.extend_from_slice(self);
        *self = &[];
        Ok(n)
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        let text = text_of(self).ok_or(not_utf8())?;
        buf.push_str(&text);
        *self = &[];
        Ok(text.len())
    }
}

impl BufRead for &[u8] {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        Ok(*self)
    }

    fn consume(&mut self, amt: usize) {
        *self = &self[amt..];
    }
}

#[rb("$1.v = $1.v.slice_mut($2..)")]
fn skip_ahead(window: &mut &mut [u8], n: usize);

impl Write for &mut [u8] {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, data: &[u8]) -> Result<usize> {
        let n = data.len().min(self.len());
        self[..n].copy_from_slice(&data[..n]);
        skip_ahead(self, n);
        Ok(n)
    }

    fn write_all(&mut self, data: &[u8]) -> Result<()> {
        if self.write(data)? < data.len() { Err(plain_error(ErrorKind::WriteZero, "failed to write whole buffer")) } else { Ok(()) }
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        let mut n = 0;
        for b in bufs {
            n += self.write(b)?;
        }
        Ok(n)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for Vec<u8> {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        self.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        self.extend_from_slice(buf);
        Ok(())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        let len = bufs.iter().map(|b| b.len()).sum();
        for b in bufs {
            self.extend_from_slice(b);
        }
        Ok(len)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Read for VecDeque<u8> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let mut front = self.as_slices().0;
        let n = front.read(buf)?;
        self.drain(..n);
        Ok(n)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
        if self.len() < buf.len() {
            self.clear();
            return Err(plain_error(ErrorKind::UnexpectedEof, "failed to fill whole buffer"));
        }
        for (slot, byte) in buf.iter_mut().zip(self.drain(..buf.len())) {
            *slot = byte;
        }
        Ok(())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let n = self.len();
        buf.extend(self.drain(..));
        Ok(n)
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        append_to_string(buf, |b| self.read_to_end(b))
    }
}

impl BufRead for VecDeque<u8> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        Ok(self.as_slices().0)
    }

    fn consume(&mut self, amt: usize) {
        self.drain(..amt);
    }
}

impl Write for VecDeque<u8> {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        self.extend(buf);
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

#[rb("$1.v = $1.v.slice_mut($2..)")]
fn skip_slices<T>(bufs: &mut &mut [T], n: usize);

#[derive(Clone, Copy)]
pub struct IoSlice<'a>(&'a [u8]);

impl<'a> IoSlice<'a> {
    #[at("core/src/io/io_slice.rs:308:13")]
    pub fn advance_slices(bufs: &mut &mut [IoSlice<'a>], n: usize) {
        let mut left = n;
        let mut whole = 0;
        for b in bufs.iter() {
            if left < b.len() {
                break;
            }
            left -= b.len();
            whole += 1;
        }
        skip_slices(bufs, whole);
        if bufs.is_empty() {
            assert!(left == 0, "advancing io slices beyond their length");
        } else {
            bufs[0].advance(left);
        }
    }

    pub fn new(buf: &'a [u8]) -> IoSlice<'a> {
        IoSlice(buf)
    }

    #[at("core/src/io/io_slice/repr_iovec.rs:30:9")]
    pub fn advance(&mut self, n: usize) {
        if self.0.len() < n {
            panic!("advancing IoSlice beyond its length");
        }
        self.0 = &self.0[n..];
    }
}

impl Deref for IoSlice<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.0
    }
}

impl fmt::Debug for IoSlice<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, f)
    }
}

pub struct IoSliceMut<'a>(&'a mut [u8]);

impl<'a> IoSliceMut<'a> {
    #[at("core/src/io/io_slice.rs:145:13")]
    pub fn advance_slices(bufs: &mut &mut [IoSliceMut<'a>], n: usize) {
        let mut left = n;
        let mut whole = 0;
        for b in bufs.iter() {
            if left < b.len() {
                break;
            }
            left -= b.len();
            whole += 1;
        }
        skip_slices(bufs, whole);
        if bufs.is_empty() {
            assert!(left == 0, "advancing io slices beyond their length");
        } else {
            bufs[0].advance(left);
        }
    }

    pub fn new(buf: &'a mut [u8]) -> IoSliceMut<'a> {
        IoSliceMut(buf)
    }

    #[at("core/src/io/io_slice/repr_iovec.rs:66:9")]
    pub fn advance(&mut self, n: usize) {
        if self.0.len() < n {
            panic!("advancing IoSliceMut beyond its length");
        }
        skip_ahead(&mut self.0, n);
    }
}

impl Deref for IoSliceMut<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.0
    }
}

impl DerefMut for IoSliceMut<'_> {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.0
    }
}

impl fmt::Debug for IoSliceMut<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, f)
    }
}

// ---- Cursor ----

#[derive(Debug, Default, Eq, PartialEq, Clone)]
pub struct Cursor<T> {
    inner: T,
    pos: u64,
}

impl<T> Cursor<T> {
    pub const fn new(inner: T) -> Cursor<T> {
        Cursor { pos: 0, inner }
    }

    pub fn into_inner(self) -> T {
        self.inner
    }

    pub const fn get_ref(&self) -> &T {
        &self.inner
    }

    pub fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }

    pub const fn position(&self) -> u64 {
        self.pos
    }

    pub fn set_position(&mut self, pos: u64) {
        self.pos = pos;
    }
}

impl<T: AsRef<[u8]>> Cursor<T> {
    fn start(&self) -> usize {
        self.pos.min(self.inner.as_ref().len() as u64) as usize
    }
}

impl<T: AsRef<[u8]>> Read for Cursor<T> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let at = self.start();
        let data = self.inner.as_ref();
        let n = buf.len().min(data.len() - at);
        buf[..n].copy_from_slice(&data[at..at + n]);
        self.pos += n as u64;
        Ok(n)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        read_each(self, bufs)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
        let left = self.inner.as_ref().len() - self.start();
        if buf.len() > left {
            self.pos = self.inner.as_ref().len() as u64;
            return Err(plain_error(ErrorKind::UnexpectedEof, "failed to fill whole buffer"));
        }
        self.read(buf)?;
        Ok(())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let data = &self.inner.as_ref()[self.start()..];
        buf.extend_from_slice(data);
        self.pos += data.len() as u64;
        Ok(data.len())
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        let text = text_of(&self.inner.as_ref()[self.start()..]).ok_or(not_utf8())?;
        buf.push_str(&text);
        self.pos += text.len() as u64;
        Ok(text.len())
    }
}

impl<T: AsRef<[u8]>> BufRead for Cursor<T> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        Ok(&self.inner.as_ref()[self.start()..])
    }

    fn consume(&mut self, amt: usize) {
        self.pos += amt as u64;
    }
}

impl<T: AsRef<[u8]>> Seek for Cursor<T> {
    fn seek(&mut self, style: SeekFrom) -> Result<u64> {
        let (base, offset) = match style {
            SeekFrom::Start(n) => {
                self.pos = n;
                return Ok(n);
            }
            SeekFrom::End(n) => (self.inner.as_ref().len() as u64, n),
            SeekFrom::Current(n) => (self.pos, n),
        };
        match base.checked_add_signed(offset) {
            Some(n) => {
                self.pos = n;
                Ok(n)
            }
            None => Err(plain_error(ErrorKind::InvalidInput, "invalid seek to a negative or overflowing position")),
        }
    }

    fn stream_position(&mut self) -> Result<u64> {
        Ok(self.pos)
    }
}

// Overwrites from `pos` on, and grows the vector if need be.
fn write_growing(pos: &mut u64, vec: &mut Vec<u8>, buf: &[u8]) -> Result<usize> {
    let at = *pos as usize;
    if vec.len() < at {
        vec.resize(at, 0);
    }
    let over = buf.len().min(vec.len() - at);
    vec[at..at + over].copy_from_slice(&buf[..over]);
    vec.extend_from_slice(&buf[over..]);
    *pos += buf.len() as u64;
    Ok(buf.len())
}

fn write_fixed(pos: &mut u64, slice: &mut [u8], buf: &[u8]) -> Result<usize> {
    let at = (*pos).min(slice.len() as u64) as usize;
    let n = buf.len().min(slice.len() - at);
    slice[at..at + n].copy_from_slice(&buf[..n]);
    *pos += n as u64;
    Ok(n)
}

impl Write for Cursor<&mut [u8]> {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_fixed(&mut self.pos, self.inner, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl<const N: usize> Write for Cursor<[u8; N]> {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_fixed(&mut self.pos, &mut self.inner, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for Cursor<&mut Vec<u8>> {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_growing(&mut self.pos, self.inner, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for Cursor<Box<[u8]>> {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_fixed(&mut self.pos, &mut self.inner, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for Cursor<Vec<u8>> {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_growing(&mut self.pos, &mut self.inner, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

// ---- BufReader ----

// How much of a buffer is in use, printed bare.
struct Usage(usize, usize);

impl fmt::Debug for Usage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.0, self.1)
    }
}

pub struct BufReader<R> {
    inner: R,
    buf: Vec<u8>,
    pos: usize,
    cap: usize,
}

impl<R: Read> BufReader<R> {
    pub fn new(inner: R) -> BufReader<R> {
        BufReader::with_capacity(DEFAULT_BUF_SIZE, inner)
    }

    pub fn with_capacity(capacity: usize, inner: R) -> BufReader<R> {
        BufReader { inner, buf: Vec::new(), pos: 0, cap: capacity }
    }
}

impl<R> BufReader<R> {
    pub fn get_ref(&self) -> &R {
        &self.inner
    }

    pub fn get_mut(&mut self) -> &mut R {
        &mut self.inner
    }

    pub fn buffer(&self) -> &[u8] {
        &self.buf[self.pos..]
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    pub fn into_inner(self) -> R {
        self.inner
    }

    fn discard_buffer(&mut self) {
        self.buf.clear();
        self.pos = 0;
    }
}

impl<R: Seek> BufReader<R> {
    pub fn seek_relative(&mut self, offset: i64) -> Result<()> {
        let target = self.pos as i64 + offset;
        if target >= 0 && target <= self.buf.len() as i64 {
            self.pos = target as usize;
            return Ok(());
        }
        self.seek(SeekFrom::Current(offset))?;
        Ok(())
    }
}

impl<R: Read> Read for BufReader<R> {
    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        let total: usize = bufs.iter().map(|b| b.len()).sum();
        if self.pos == self.buf.len() && total >= self.cap {
            self.discard_buffer();
            return self.inner.read_vectored(bufs);
        }
        let mut rest = self.fill_buf()?;
        let n = rest.read_vectored(bufs)?;
        self.consume(n);
        Ok(n)
    }

    fn bytes_left(&self) -> (usize, Option<usize>) {
        let held = self.buf.len() - self.pos;
        let (least, most) = self.inner.bytes_left();
        (least + held, most.and_then(|n| n.checked_add(held)))
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        if self.pos == self.buf.len() && buf.len() >= self.cap {
            self.discard_buffer();
            return self.inner.read(buf);
        }
        let mut rest = self.fill_buf()?;
        let n = rest.read(buf)?;
        self.consume(n);
        Ok(n)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let held = self.buf.len() - self.pos;
        buf.extend_from_slice(&self.buf[self.pos..]);
        self.discard_buffer();
        Ok(held + self.inner.read_to_end(buf)?)
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        if buf.is_empty() {
            return append_to_string(buf, |b| self.read_to_end(b));
        }
        let mut bytes = Vec::new();
        self.read_to_end(&mut bytes)?;
        let text = text_of(&bytes).ok_or(not_utf8())?;
        buf.push_str(&text);
        Ok(text.len())
    }
}

#[at("alloc/src/io/buffered/bufreader.rs:598:40")]
fn before(pos: u64, held: u64) -> u64 {
    pos.checked_sub(held).expect("overflow when subtracting remaining buffer size from inner stream position")
}

// A reader may say it read more than there was room for.
#[at("core/src/io/borrowed_buf.rs:380:9")]
fn believe(n: usize, init_unfilled: usize) {
    assert!(n <= init_unfilled);
}

impl<R: Read> BufRead for BufReader<R> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        if self.pos >= self.buf.len() {
            self.pos = 0;
            self.buf.clear();
            let mut chunk = vec![0; self.cap];
            let n = self.inner.read(&mut chunk)?;
            believe(n, chunk.len());
            chunk.truncate(n);
            self.buf = chunk;
        }
        Ok(&self.buf[self.pos..])
    }

    fn consume(&mut self, amt: usize) {
        self.pos = (self.pos + amt).min(self.buf.len());
    }
}

impl<R: fmt::Debug> fmt::Debug for BufReader<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BufReader").field("reader", &self.inner).field("buffer", &Usage(self.buf.len() - self.pos, self.cap)).finish()
    }
}

impl<R: Seek> Seek for BufReader<R> {
    fn seek(&mut self, pos: SeekFrom) -> Result<u64> {
        let result = if let SeekFrom::Current(n) = pos {
            let held = (self.buf.len() - self.pos) as i64;
            match n.checked_sub(held) {
                Some(offset) => self.inner.seek(SeekFrom::Current(offset))?,
                None => {
                    self.inner.seek(SeekFrom::Current(-held))?;
                    self.discard_buffer();
                    self.inner.seek(SeekFrom::Current(n))?
                }
            }
        } else {
            self.inner.seek(pos)?
        };
        self.discard_buffer();
        Ok(result)
    }

    fn stream_position(&mut self) -> Result<u64> {
        let held = (self.buf.len() - self.pos) as u64;
        self.inner.stream_position().map(|pos| before(pos, held))
    }

    fn seek_relative(&mut self, offset: i64) -> Result<()> {
        BufReader::seek_relative(self, offset)
    }
}

// ---- BufWriter and LineWriter ----

pub struct BufWriter<W: Write> {
    inner: W,
    buf: Vec<u8>,
    cap: usize,
    panicked: bool,
}

impl<W: Write> BufWriter<W> {
    pub fn new(inner: W) -> BufWriter<W> {
        BufWriter::with_capacity(DEFAULT_BUF_SIZE, inner)
    }

    pub fn with_capacity(capacity: usize, inner: W) -> BufWriter<W> {
        BufWriter { inner, buf: Vec::new(), cap: capacity, panicked: false }
    }

    pub fn into_inner(self) -> std::result::Result<W, IntoInnerError<BufWriter<W>>> {
        let mut me = self;
        match me.flush_buf() {
            Err(e) => Err(IntoInnerError(me, e)),
            Ok(()) => Ok(me.into_parts().0),
        }
    }

    pub fn into_parts(self) -> (W, std::result::Result<Vec<u8>, WriterPanicked>) {
        let mut me = self;
        let buf = std::mem::take(&mut me.buf);
        let buf = if me.panicked { Err(WriterPanicked { buf }) } else { Ok(buf) };
        me.panicked = true;
        (me.inner, buf)
    }

    fn flush_buf(&mut self) -> Result<()> {
        let mut written = 0;
        let mut result = Ok(());
        while written < self.buf.len() {
            self.panicked = true;
            let r = self.inner.write(&self.buf[written..]);
            self.panicked = false;
            match r {
                Ok(0) => {
                    result = Err(plain_error(ErrorKind::WriteZero, "failed to write the buffered data"));
                    break;
                }
                Ok(n) => written += n,
                Err(e) if e.is_interrupted() => {}
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        self.buf.drain(..written);
        result
    }

    fn write_to_buf(&mut self, buf: &[u8]) -> usize {
        let n = (self.cap - self.buf.len()).min(buf.len());
        self.buf.extend_from_slice(&buf[..n]);
        n
    }

    pub fn get_ref(&self) -> &W {
        &self.inner
    }

    pub fn get_mut(&mut self) -> &mut W {
        &mut self.inner
    }

    pub fn buffer(&self) -> &[u8] {
        &self.buf
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }
}

impl<W: Write> Write for BufWriter<W> {
    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        let mut total = 0usize;
        if self.inner.is_write_vectored() {
            for buf in bufs {
                total = total.saturating_add(buf.len());
                if total > self.cap - self.buf.len() && !self.buf.is_empty() {
                    self.flush_buf()?;
                }
                if total >= self.cap {
                    self.panicked = true;
                    let r = self.inner.write_vectored(bufs);
                    self.panicked = false;
                    return r;
                }
            }
            for buf in bufs {
                self.buf.extend_from_slice(buf);
            }
            return Ok(total);
        }
        for buf in bufs.iter().filter(|b| !b.is_empty()) {
            if total == 0 {
                let n = self.write(buf)?;
                if self.buf.is_empty() {
                    return Ok(n);
                }
            } else if buf.len() <= self.cap - self.buf.len() {
                self.buf.extend_from_slice(buf);
            } else {
                break;
            }
            total += buf.len();
        }
        Ok(total)
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        match at_once(&args, self.cap - self.buf.len()) {
            Some(text) => self.write_all(text.as_bytes()),
            None => self.write_fmt_pieces(args),
        }
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        if buf.len() >= self.cap - self.buf.len() {
            if buf.len() > self.cap - self.buf.len() {
                self.flush_buf()?;
            }
            if buf.len() >= self.cap {
                self.panicked = true;
                let r = self.inner.write(buf);
                self.panicked = false;
                return r;
            }
        }
        self.buf.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        if buf.len() >= self.cap - self.buf.len() {
            if buf.len() > self.cap - self.buf.len() {
                self.flush_buf()?;
            }
            if buf.len() >= self.cap {
                self.panicked = true;
                let r = self.inner.write_all(buf);
                self.panicked = false;
                return r;
            }
        }
        self.buf.extend_from_slice(buf);
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        self.flush_buf()?;
        self.inner.flush()
    }
}

impl<W: Write + Seek> Seek for BufWriter<W> {
    fn seek(&mut self, pos: SeekFrom) -> Result<u64> {
        self.flush_buf()?;
        self.inner.seek(pos)
    }
}

impl<W: Write + fmt::Debug> fmt::Debug for BufWriter<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BufWriter").field("writer", &self.inner).field("buffer", &Usage(self.buf.len(), self.cap)).finish()
    }
}

impl<W: Write> Drop for BufWriter<W> {
    fn drop(&mut self) {
        if !self.panicked {
            let _ = self.flush_buf();
        }
    }
}

pub struct WriterPanicked {
    buf: Vec<u8>,
}

impl WriterPanicked {
    pub fn into_inner(self) -> Vec<u8> {
        self.buf
    }
}

impl fmt::Display for WriterPanicked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad("BufWriter inner writer panicked, what data remains unwritten is not known")
    }
}

impl fmt::Debug for WriterPanicked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WriterPanicked").field("buffer", &Usage(self.buf.len(), self.buf.capacity())).finish()
    }
}

impl error::Error for WriterPanicked {}

#[derive(Debug)]
pub struct IntoInnerError<W>(W, Error);

impl<W> IntoInnerError<W> {
    pub fn error(&self) -> &Error {
        &self.1
    }

    pub fn into_inner(self) -> W {
        self.0
    }

    pub fn into_error(self) -> Error {
        self.1
    }

    pub fn into_parts(self) -> (Error, W) {
        (self.1, self.0)
    }
}

impl<W> From<IntoInnerError<W>> for Error {
    fn from(e: IntoInnerError<W>) -> Error {
        e.1
    }
}

impl<W> fmt::Display for IntoInnerError<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.1)
    }
}

impl<W: Send + fmt::Debug> error::Error for IntoInnerError<W> {}

pub struct LineWriter<W: Write> {
    inner: BufWriter<W>,
}

impl<W: Write> LineWriter<W> {
    pub fn new(inner: W) -> LineWriter<W> {
        LineWriter::with_capacity(1024, inner)
    }

    pub fn with_capacity(capacity: usize, inner: W) -> LineWriter<W> {
        LineWriter { inner: BufWriter::with_capacity(capacity, inner) }
    }

    pub fn get_ref(&self) -> &W {
        self.inner.get_ref()
    }

    pub fn get_mut(&mut self) -> &mut W {
        self.inner.get_mut()
    }

    pub fn into_inner(self) -> std::result::Result<W, IntoInnerError<LineWriter<W>>> {
        self.inner.into_inner().map_err(|e| IntoInnerError(LineWriter { inner: e.0 }, e.1))
    }

    fn flush_if_completed_line(&mut self) -> Result<()> {
        if self.inner.buf.last() == Some(&b'\n') { self.inner.flush_buf() } else { Ok(()) }
    }
}

impl<W: Write> Write for LineWriter<W> {
    fn is_write_vectored(&self) -> bool {
        self.inner.inner.is_write_vectored()
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        if !self.is_write_vectored() {
            return match bufs.iter().find(|b| !b.is_empty()) {
                Some(buf) => self.write(buf),
                None => Ok(0),
            };
        }
        let bufs = &bufs[..bufs.len().min(1024)];
        let Some(last) = bufs.iter().rposition(|b| b.contains(&b'\n')) else {
            self.flush_if_completed_line()?;
            return self.inner.write_vectored(bufs);
        };
        self.inner.flush_buf()?;
        let (lines, tail) = bufs.split_at(last + 1);
        let mut n = self.inner.inner.write_vectored(lines)?;
        if n == 0 || n < lines.iter().map(|b| b.len()).sum() {
            return Ok(n);
        }
        for buf in tail.iter().filter(|b| !b.is_empty()) {
            let k = self.inner.write_to_buf(buf);
            if k == 0 {
                break;
            }
            n += k;
        }
        Ok(n)
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        let newline = match memrchr(buf, b'\n') {
            None => {
                self.flush_if_completed_line()?;
                return self.inner.write(buf);
            }
            Some(i) => i + 1,
        };
        self.inner.flush_buf()?;
        let flushed = self.inner.inner.write(&buf[..newline])?;
        if flushed == 0 {
            return Ok(0);
        }
        let tail = if flushed >= newline {
            let tail = &buf[flushed..];
            if tail.len() > self.inner.cap { &tail[..self.inner.cap] } else { tail }
        } else if newline - flushed <= self.inner.cap {
            &buf[flushed..newline]
        } else {
            let scan = &buf[flushed..][..self.inner.cap];
            match memrchr(scan, b'\n') {
                Some(i) => &scan[..i + 1],
                None => scan,
            }
        };
        let buffered = self.inner.write_to_buf(tail);
        Ok(flushed + buffered)
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        match memrchr(buf, b'\n') {
            None => {
                self.flush_if_completed_line()?;
                self.inner.write_all(buf)
            }
            Some(i) => {
                let lines = &buf[..i + 1];
                if self.inner.buf.is_empty() {
                    self.inner.inner.write_all(lines)?;
                } else {
                    self.inner.write_all(lines)?;
                    self.inner.flush_buf()?;
                }
                self.inner.write_all(&buf[i + 1..])
            }
        }
    }

    fn flush(&mut self) -> Result<()> {
        self.inner.flush()
    }
}

impl<W: Write + fmt::Debug> fmt::Debug for LineWriter<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LineWriter").field("writer", self.get_ref()).field("buffer", &Usage(self.inner.buf.len(), self.inner.cap)).finish_non_exhaustive()
    }
}

// ---- odds and ends ----

// ---- pipe ----

#[rb("Rust::Sys.pipe")]
fn make_pipe() -> std::result::Result<(Handle, Handle), i32>;

pub fn pipe() -> Result<(PipeReader, PipeWriter)> {
    let (r, w) = check(make_pipe())?;
    Ok((PipeReader { handle: r }, PipeWriter { handle: w }))
}

pub struct PipeReader {
    handle: Handle,
}

pub struct PipeWriter {
    handle: Handle,
}

impl PipeReader {
    pub(crate) fn handle(&self) -> &Handle {
        &self.handle
    }

    pub fn try_clone(&self) -> Result<PipeReader> {
        Ok(PipeReader { handle: check(duplicate(&self.handle))? })
    }
}

impl PipeWriter {
    pub(crate) fn handle(&self) -> &Handle {
        &self.handle
    }

    pub fn try_clone(&self) -> Result<PipeWriter> {
        Ok(PipeWriter { handle: check(duplicate(&self.handle))? })
    }
}

impl Drop for PipeReader {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

impl Drop for PipeWriter {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

#[rb("$1.fileno")]
fn number_of(h: &Handle) -> i32;

impl fmt::Debug for PipeReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PipeReader(AnonPipe(FileDesc(OwnedFd {{ fd: {} }})))", number_of(&self.handle))
    }
}

impl fmt::Debug for PipeWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PipeWriter(AnonPipe(FileDesc(OwnedFd {{ fd: {} }})))", number_of(&self.handle))
    }
}

impl Read for PipeReader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        read_into(&self.handle, buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        read_each(self, bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        read_rest(&self.handle, buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        append_to_string(buf, |b| self.read_to_end(b))
    }
}

impl Read for &PipeReader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        read_into(&self.handle, buf)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        read_each(self, bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        read_rest(&self.handle, buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        append_to_string(buf, |b| self.read_to_end(b))
    }
}

impl Write for PipeWriter {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_from(&self.handle, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for &PipeWriter {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        write_from(&self.handle, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

// What std does by specialization: a reader that has a buffer of its own hands that over, and a writer that has one is
// read into.
trait Poured: Read {
    fn held_room(&self) -> usize;
    fn pour_into<W: Write + ?Sized>(&mut self, to: &mut W) -> Result<u64>;
}

impl<T: Read + ?Sized> Poured for T {
    fn held_room(&self) -> usize {
        0
    }

    fn pour_into<W: Write + ?Sized>(&mut self, _to: &mut W) -> Result<u64> {
        unreachable!()
    }
}

impl Poured for &[u8] {
    fn held_room(&self) -> usize {
        usize::MAX
    }

    fn pour_into<W: Write + ?Sized>(&mut self, to: &mut W) -> Result<u64> {
        to.write_all(self)?;
        let n = self.len();
        *self = &[];
        Ok(n as u64)
    }
}

impl Poured for VecDeque<u8> {
    fn held_room(&self) -> usize {
        usize::MAX
    }

    fn pour_into<W: Write + ?Sized>(&mut self, to: &mut W) -> Result<u64> {
        let (a, b) = self.as_slices();
        to.write_all(a)?;
        to.write_all(b)?;
        let n = self.len();
        self.clear();
        Ok(n as u64)
    }
}

impl<R: Read> Poured for BufReader<R> {
    fn held_room(&self) -> usize {
        self.cap
    }

    fn pour_into<W: Write + ?Sized>(&mut self, to: &mut W) -> Result<u64> {
        let mut n = 0;
        loop {
            match self.fill_buf() {
                Ok(_) => {}
                Err(e) if e.is_interrupted() => continue,
                Err(e) => return Err(e),
            }
            if self.buffer().is_empty() {
                return Ok(n);
            }
            to.write_all(self.buffer())?;
            n += self.buffer().len() as u64;
            self.discard_buffer();
        }
    }
}

trait Filled: Write {
    fn room(&self) -> usize;
    fn fill_from<R: Read + ?Sized>(&mut self, from: &mut R) -> Result<u64>;
}

impl<T: Write + ?Sized> Filled for T {
    fn room(&self) -> usize {
        0
    }

    fn fill_from<R: Read + ?Sized>(&mut self, from: &mut R) -> Result<u64> {
        copy_through(from, self)
    }
}

impl Filled for Vec<u8> {
    fn room(&self) -> usize {
        self.capacity() - self.len()
    }

    fn fill_from<R: Read + ?Sized>(&mut self, from: &mut R) -> Result<u64> {
        from.read_to_end(self).map(|n| n as u64)
    }
}

impl<W: Write> Filled for BufWriter<W> {
    fn room(&self) -> usize {
        self.cap
    }

    fn fill_from<R: Read + ?Sized>(&mut self, from: &mut R) -> Result<u64> {
        if self.cap < DEFAULT_BUF_SIZE {
            return copy_through(from, self);
        }
        let mut n = 0;
        loop {
            if self.cap - self.buf.len() < DEFAULT_BUF_SIZE {
                self.flush_buf()?;
                continue;
            }
            let mut chunk = vec![0u8; self.cap - self.buf.len()];
            match from.read(&mut chunk) {
                Ok(0) => return Ok(n),
                Ok(k) => {
                    self.buf.extend_from_slice(&chunk[..k]);
                    n += k as u64;
                }
                Err(e) if e.is_interrupted() => {}
                Err(e) => return Err(e),
            }
        }
    }
}

pub fn copy<R: Read + ?Sized, W: Write + ?Sized>(reader: &mut R, writer: &mut W) -> Result<u64> {
    let held = <R as Poured>::held_room(reader);
    if held >= DEFAULT_BUF_SIZE && held >= <W as Filled>::room(writer) { <R as Poured>::pour_into(reader, writer) } else { <W as Filled>::fill_from(writer, reader) }
}

fn copy_through<R: Read + ?Sized, W: Write + ?Sized>(reader: &mut R, writer: &mut W) -> Result<u64> {
    let mut buf = vec![0u8; DEFAULT_BUF_SIZE];
    let mut len = 0;
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => return Ok(len),
            Ok(n) => n,
            Err(e) if e.is_interrupted() => continue,
            Err(e) => return Err(e),
        };
        writer.write_all(&buf[..n])?;
        len += n as u64;
    }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Empty;

pub const fn empty() -> Empty {
    Empty
}

impl Read for Empty {
    fn bytes_left(&self) -> (usize, Option<usize>) {
        (0, Some(0))
    }

    fn read(&mut self, _buf: &mut [u8]) -> Result<usize> {
        Ok(0)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        read_each(self, bufs)
    }
}

impl BufRead for Empty {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        Ok(&[])
    }

    fn consume(&mut self, _n: usize) {}
}

impl Seek for Empty {
    fn seek(&mut self, _pos: SeekFrom) -> Result<u64> {
        Ok(0)
    }
}

impl Write for Empty {
    // Nobody looks at the arguments.
    fn write_fmt(&mut self, _args: fmt::Arguments<'_>) -> Result<()> {
        Ok(())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone)]
pub struct Repeat {
    byte: u8,
}

pub const fn repeat(byte: u8) -> Repeat {
    Repeat { byte }
}

impl Read for Repeat {
    fn bytes_left(&self) -> (usize, Option<usize>) {
        (usize::MAX, None)
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        buf.fill(self.byte);
        Ok(buf.len())
    }

    fn read_to_end(&mut self, _buf: &mut Vec<u8>) -> Result<usize> {
        Err(ErrorKind::OutOfMemory.into())
    }

    fn read_to_string(&mut self, _buf: &mut String) -> Result<usize> {
        Err(ErrorKind::OutOfMemory.into())
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        read_each(self, bufs)
    }
}

impl fmt::Debug for Repeat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Repeat { .. }")
    }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Sink;

pub const fn sink() -> Sink {
    Sink
}

impl Write for Sink {
    // Nobody looks at the arguments.
    fn write_fmt(&mut self, _args: fmt::Arguments<'_>) -> Result<()> {
        Ok(())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for &Sink {
    // Nobody looks at the arguments.
    fn write_fmt(&mut self, _args: fmt::Arguments<'_>) -> Result<()> {
        Ok(())
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

// ---- the process's own streams ----

pub trait IsTerminal {
    fn is_terminal(&self) -> bool;
}

#[rb("Rust::Sys.stdin_fill")]
fn stdin_fill() -> std::result::Result<Vec<u8>, i32>;
#[rb("Rust::Sys.stdin_read($1)")]
fn stdin_read(n: usize) -> std::result::Result<Vec<u8>, i32>;
#[rb("Rust::Sys.stdin_rest")]
fn stdin_rest() -> std::result::Result<Vec<u8>, i32>;
#[rb("Rust::Sys.stdin_skip($1)")]
fn stdin_skip(n: usize);
#[rb("Rust::Sys.stdin_line($1)")]
fn stdin_line(buf: &mut String) -> std::result::Result<Option<usize>, i32>;
#[rb("Rust::Sys.write_text(STDOUT, $1)")]
fn print_text(text: &str) -> std::result::Result<(), i32>;
#[rb("Rust::Sys.write_bytes(STDOUT, $1)")]
fn print_bytes(bytes: &[u8]) -> std::result::Result<(), i32>;
#[rb("Rust::Sys.flush(STDOUT)")]
fn flush_stdout() -> std::result::Result<(), i32>;
#[rb("Rust::Sys.write_text(STDERR, $1)")]
fn eprint_text(text: &str) -> std::result::Result<(), i32>;
#[rb("Rust::Sys.write_bytes(STDERR, $1)")]
fn eprint_bytes(bytes: &[u8]) -> std::result::Result<(), i32>;

pub struct Stdin;

impl Read for Stdin {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let bytes = check(stdin_read(buf.len()))?;
        buf[..bytes.len()].copy_from_slice(&bytes);
        Ok(bytes.len())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let bytes = check(stdin_rest())?;
        buf.extend_from_slice(&bytes);
        Ok(bytes.len())
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        append_to_string(buf, |b| self.read_to_end(b))
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        read_each(self, bufs)
    }
}

impl IsTerminal for Stdin {
    #[rb("$stdin.tty?")]
    fn is_terminal(&self) -> bool;
}

impl fmt::Debug for Stdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Stdin { .. }")
    }
}

pub struct StdinLock;

impl Read for StdinLock {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let bytes = check(stdin_read(buf.len()))?;
        buf[..bytes.len()].copy_from_slice(&bytes);
        Ok(bytes.len())
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        let bytes = check(stdin_rest())?;
        buf.extend_from_slice(&bytes);
        Ok(bytes.len())
    }

    fn read_to_string(&mut self, buf: &mut String) -> Result<usize> {
        append_to_string(buf, |b| self.read_to_end(b))
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> Result<usize> {
        read_each(self, bufs)
    }
}

impl IsTerminal for StdinLock {
    #[rb("$stdin.tty?")]
    fn is_terminal(&self) -> bool;
}

impl fmt::Debug for StdinLock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StdinLock { .. }")
    }
}

pub fn stdin() -> Stdin {
    Stdin
}

impl Stdin {
    pub fn lock(&self) -> StdinLock<'static> {
        hold_stdin();
        StdinLock
    }

    pub fn read_line(&self, buf: &mut String) -> Result<usize> {
        check(stdin_line(buf))?.ok_or(not_utf8())
    }

    pub fn lines(self) -> Lines<StdinLock<'static>> {
        self.lock().lines()
    }
}

#[rb("Rust::Sys.hold($stdin)")]
fn hold_stdin();
#[rb("Rust::Sys.let_go($stdin)")]
fn let_go_of_stdin();

impl Drop for StdinLock {
    fn drop(&mut self) {
        let_go_of_stdin();
    }
}

impl BufRead for StdinLock<'_> {
    fn fill_buf(&mut self) -> Result<&[u8]> {
        check(stdin_fill())
    }

    fn consume(&mut self, amt: usize) {
        stdin_skip(amt);
    }

    fn read_line(&mut self, buf: &mut String) -> Result<usize> {
        check(stdin_line(buf))?.ok_or(not_utf8())
    }
}

pub fn stdout() -> Stdout {
    Stdout
}

impl Stdout {
    pub fn lock(&self) -> StdoutLock<'static> {
        hold_stdout();
        StdoutLock
    }
}

#[rb("Rust::Sys.hold(STDOUT)")]
fn hold_stdout();
#[rb("Rust::Sys.let_go(STDOUT)")]
fn let_go_stdout();

impl Drop for StdoutLock {
    fn drop(&mut self) {
        let_go_stdout();
    }
}

pub struct Stdout;

impl fmt::Debug for Stdout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Stdout { .. }")
    }
}

impl IsTerminal for Stdout {
    #[rb("STDOUT.tty?")]
    fn is_terminal(&self) -> bool;
}

pub struct StdoutLock;

impl fmt::Debug for StdoutLock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StdoutLock { .. }")
    }
}

impl IsTerminal for StdoutLock {
    #[rb("STDOUT.tty?")]
    fn is_terminal(&self) -> bool;
}

impl Write for Stdout {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        check(print_bytes(buf))?;
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        check(print_bytes(buf))
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        check(print_text(&args.to_string()))
    }

    fn flush(&mut self) -> Result<()> {
        check(flush_stdout())
    }
}

impl Write for &Stdout {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        check(print_bytes(buf))?;
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        check(print_bytes(buf))
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        check(print_text(&args.to_string()))
    }

    fn flush(&mut self) -> Result<()> {
        check(flush_stdout())
    }
}

impl Write for StdoutLock {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        check(print_bytes(buf))?;
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        check(print_bytes(buf))
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        check(print_text(&args.to_string()))
    }

    fn flush(&mut self) -> Result<()> {
        check(flush_stdout())
    }
}

pub fn stderr() -> Stderr {
    Stderr
}

impl Stderr {
    pub fn lock(&self) -> StderrLock<'static> {
        hold_stderr();
        StderrLock
    }
}

#[rb("Rust::Sys.hold(STDERR)")]
fn hold_stderr();
#[rb("Rust::Sys.let_go(STDERR)")]
fn let_go_stderr();

impl Drop for StderrLock {
    fn drop(&mut self) {
        let_go_stderr();
    }
}

pub struct Stderr;

impl fmt::Debug for Stderr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Stderr { .. }")
    }
}

impl IsTerminal for Stderr {
    #[rb("STDERR.tty?")]
    fn is_terminal(&self) -> bool;
}

pub struct StderrLock;

impl fmt::Debug for StderrLock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StderrLock { .. }")
    }
}

impl IsTerminal for StderrLock {
    #[rb("STDERR.tty?")]
    fn is_terminal(&self) -> bool;
}

impl Write for Stderr {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        check(eprint_bytes(buf))?;
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        check(eprint_bytes(buf))
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        check(eprint_text(&args.to_string()))
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for &Stderr {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        check(eprint_bytes(buf))?;
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        check(eprint_bytes(buf))
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        check(eprint_text(&args.to_string()))
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Write for StderrLock {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        check(eprint_bytes(buf))?;
        Ok(buf.len())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> Result<usize> {
        write_each(self, bufs)
    }

    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        check(eprint_bytes(buf))
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        check(eprint_text(&args.to_string()))
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

