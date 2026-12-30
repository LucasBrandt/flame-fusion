use std::io;
use std::fmt;

// An OsStr is a Ruby string, which may or may not be valid UTF-8, just like the real one.
pub struct OsStr;
pub struct OsString;

impl OsStr {
    pub fn new<S: AsRef<OsStr> + ?Sized>(s: &S) -> &OsStr {
        s.as_ref()
    }

    #[rb("Rust::Sys.utf8($0)")]
    pub fn to_str(&self) -> Option<&str>;
    #[rb("Rust::Sys.lossy($0)")]
    pub fn to_string_lossy(&self) -> Cow<'_, str>;
    #[rb("$0.dup")]
    pub fn to_os_string(&self) -> OsString;
    #[rb("$0")]
    pub fn into_os_string(self) -> OsString;
    #[rb("$0.empty?")]
    pub fn is_empty(&self) -> bool;
    #[rb("$0.bytesize")]
    pub fn len(&self) -> usize;
    #[rb("$0.bytes")]
    pub fn as_encoded_bytes(&self) -> &[u8];
    #[rb("Rust::Sys.text($1)")]
    pub fn from_encoded_bytes_unchecked(bytes: &[u8]) -> &OsStr;
    #[rb("$0.ascii_only?")]
    pub fn is_ascii(&self) -> bool;
    #[rb("Rust::Sys.swap_case($0, :downcase)")]
    pub fn to_ascii_lowercase(&self) -> OsString;
    #[rb("Rust::Sys.swap_case($0, :upcase)")]
    pub fn to_ascii_uppercase(&self) -> OsString;
    #[rb("$0.replace(Rust::Sys.swap_case($0, :downcase))")]
    pub fn make_ascii_lowercase(&mut self);
    #[rb("$0.replace(Rust::Sys.swap_case($0, :upcase))")]
    pub fn make_ascii_uppercase(&mut self);

    pub fn eq_ignore_ascii_case<S: AsRef<OsStr>>(&self, other: S) -> bool {
        self.to_ascii_lowercase() == other.as_ref().to_ascii_lowercase()
    }

    pub fn display(&self) -> Display<'_> {
        Display { text: self }
    }
}

#[cfg(low)]
pub mod c_str {
    pub use super::{CStr, CString, FromBytesUntilNulError, FromBytesWithNulError, FromVecWithNulError, IntoStringError, NulError};
}

pub mod os_str {
    pub use super::{Display, OsStr, OsString};
}

pub struct Display<'a> {
    text: &'a OsStr,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.text.to_string_lossy())
    }
}

impl fmt::Debug for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.text, f)
    }
}

impl OsString {
    #[rb("+\"\"")]
    pub fn new() -> OsString;
    #[rb("$C(+\"\", $1)")]
    pub fn with_capacity(capacity: usize) -> OsString;
    #[rb("$0")]
    pub fn as_os_str(&self) -> &OsStr;
    #[rb("Rust::Sys.into_utf8($0)")]
    pub fn into_string(self) -> Result<String, OsString>;
    #[rb("$0.bytes")]
    pub fn into_encoded_bytes(self) -> Vec<u8>;
    #[rb("Rust::Sys.text($1)")]
    pub fn from_encoded_bytes_unchecked(bytes: Vec<u8>) -> OsString;
    #[rb("$0.clear")]
    pub fn clear(&mut self);
    #[rb("Rust.capacity($0, 1)")]
    pub fn capacity(&self) -> usize;
    #[rb("Rust.reserve($0, $1, $B)")]
    pub fn reserve(&mut self, n: usize);
    #[rb("Rust.reserve($0, $1, $B)")]
    pub fn reserve_exact(&mut self, n: usize);
    #[rb("Rust.shrink($0)")]
    pub fn shrink_to_fit(&mut self);
    #[rb("Rust.shrink($0, $1)")]
    pub fn shrink_to(&mut self, n: usize);
    #[rb("Rust.try_reserve($0, $1, $B)")]
    pub fn try_reserve(&mut self, n: usize) -> Result<(), TryReserveError>;
    #[rb("Rust.try_reserve($0, $1, $B)")]
    pub fn try_reserve_exact(&mut self, n: usize) -> Result<(), TryReserveError>;
    #[rb("$0")]
    pub fn into_boxed_os_str(self) -> Box<OsStr>;
    #[rb("$0")]
    pub fn leak<'a>(self) -> &'a mut OsStr;

    pub fn push<T: AsRef<OsStr>>(&mut self, s: T) {
        append(self, s.as_ref());
    }
}

#[rb("Rust::Sys.append($1, $2)")]
fn append(to: &mut OsString, s: &OsStr);

impl std::ops::Deref for OsString {
    type Target = OsStr;
    #[rb("$0")]
    fn deref(&self) -> &OsStr;
}

impl ToOwned for OsStr {
    type Owned = OsString;
    #[rb("$0.dup")]
    fn to_owned(&self) -> OsString;
}

impl Default for OsString {
    fn default() -> OsString {
        OsString::new()
    }
}

impl From<String> for OsString {
    #[rb("$1")]
    fn from(s: String) -> OsString;
}

impl<T: ?Sized + AsRef<OsStr>> From<&T> for OsString {
    fn from(s: &T) -> OsString {
        s.as_ref().to_os_string()
    }
}

impl<'a> TryFrom<&'a OsStr> for &'a str {
    type Error = std::str::Utf8Error;
    fn try_from(s: &'a OsStr) -> Result<&'a str, std::str::Utf8Error> {
        std::str::from_utf8(s.as_encoded_bytes())?;
        Ok(s.to_str().unwrap())
    }
}

impl<'a> From<std::borrow::Cow<'a, OsStr>> for OsString {
    fn from(s: std::borrow::Cow<'a, OsStr>) -> OsString {
        s.into_owned()
    }
}

impl From<PathBuf> for OsString {
    #[rb("$1.s")]
    fn from(p: PathBuf) -> OsString;
}

impl std::str::FromStr for OsString {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<OsString, std::convert::Infallible> {
        Ok(OsString::from(s))
    }
}

macro_rules! collected {
    ($($of:ty)*) => {
        $(impl<'a> FromIterator<$of> for OsString {
            fn from_iter<I: IntoIterator<Item = $of>>(iter: I) -> OsString {
                let mut out = OsString::new();
                out.extend(iter);
                out
            }
        }
        impl<'a> Extend<$of> for OsString {
            fn extend<I: IntoIterator<Item = $of>>(&mut self, iter: I) {
                for p in iter {
                    self.push(p);
                }
            }
        })*
    };
}
collected!(OsString &'a OsStr Cow<'a, OsStr>);

impl fmt::Write for OsString {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push(s);
        Ok(())
    }
}

use std::path::PathBuf;

// ---- C strings ----

// The bytes, with the nul that ends them. A CStr is a view of them, so making one costs nothing
// and it starts at the same address.
#[cfg(low)]
#[derive(PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CStr {
    all: &'static [u8],
}

#[cfg(low)]
#[derive(PartialEq, Eq, Hash, PartialOrd, Ord, Clone)]
pub struct CString {
    inner: Vec<u8>,
}

#[cfg(low)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FromBytesWithNulError {
    InteriorNul { position: usize },
    NotNulTerminated,
}

#[cfg(low)]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FromBytesUntilNulError(());

#[cfg(low)]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NulError(usize, Vec<u8>);

#[cfg(low)]
#[derive(Clone, PartialEq, Eq, Debug)]
enum FromBytesWithNulErrorKind {
    InteriorNul(usize),
    NotNulTerminated,
}

#[cfg(low)]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FromVecWithNulError {
    error_kind: FromBytesWithNulErrorKind,
    bytes: Vec<u8>,
}

#[cfg(low)]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IntoStringError {
    inner: CString,
    error: std::str::Utf8Error,
}

#[cfg(low)]
impl CStr {
    pub(crate) fn literal(all: &[u8]) -> &CStr {
        &CStr { all }
    }

    pub unsafe fn from_ptr<'a>(p: *const c_char) -> &'a CStr {
        let p = p as *const u8;
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        &CStr { all: std::slice::from_raw_parts(p, n + 1) }
    }

    pub fn from_bytes_with_nul(bytes: &[u8]) -> Result<&CStr, FromBytesWithNulError> {
        match bytes.iter().position(|b| *b == 0) {
            Some(at) if at + 1 == bytes.len() => Ok(&CStr { all: bytes }),
            Some(position) => Err(FromBytesWithNulError::InteriorNul { position }),
            None => Err(FromBytesWithNulError::NotNulTerminated),
        }
    }

    pub fn from_bytes_until_nul(bytes: &[u8]) -> Result<&CStr, FromBytesUntilNulError> {
        match bytes.iter().position(|b| *b == 0) {
            Some(at) => Ok(&CStr { all: &bytes[..at + 1] }),
            None => Err(FromBytesUntilNulError(())),
        }
    }

    pub unsafe fn from_bytes_with_nul_unchecked(bytes: &[u8]) -> &CStr {
        &CStr { all: bytes }
    }

    pub fn as_ptr(&self) -> *const c_char {
        self.all.as_ptr() as *const c_char
    }

    pub fn count_bytes(&self) -> usize {
        self.all.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.all.len() == 1
    }

    pub fn to_bytes(&self) -> &[u8] {
        &self.all[..self.all.len() - 1]
    }

    pub fn to_bytes_with_nul(&self) -> &[u8] {
        self.all
    }

    pub fn bytes(&self) -> std::vec::IntoIter<u8> {
        self.to_bytes().to_vec().into_iter()
    }

    pub fn to_str(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(self.to_bytes())
    }

    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(self.to_bytes())
    }

    pub fn display(&self) -> String {
        String::from_utf8_lossy(self.to_bytes()).into_owned()
    }

    pub fn to_owned(&self) -> CString {
        CString { inner: self.all.to_vec() }
    }

    pub fn clone_into(&self, to: &mut CString) {
        to.inner.clear();
        to.inner.extend_from_slice(self.all);
    }

    pub fn into_c_string(self) -> CString {
        CString { inner: self.all.to_vec() }
    }
}

pub fn show_c(bytes: &[u8], f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("\"")?;
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '\0' => f.write_str("\\0")?,
                '\x01'..='\x7f' => write!(f, "{}", std::ascii::escape_default(c as u8))?,
                _ => write!(f, "{}", c.escape_debug())?,
            }
        }
        for b in chunk.invalid() {
            write!(f, "{}", std::ascii::escape_default(*b))?;
        }
    }
    f.write_str("\"")
}

#[cfg(low)]
impl fmt::Debug for CStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        show_c(self.to_bytes(), f)
    }
}

#[cfg(low)]
impl CString {
    pub fn new<T: Into<Vec<u8>>>(t: T) -> Result<CString, NulError> {
        let mut inner: Vec<u8> = t.into();
        match inner.iter().position(|b| *b == 0) {
            Some(at) => Err(NulError(at, inner)),
            None => {
                inner.push(0);
                Ok(CString { inner })
            }
        }
    }

    pub unsafe fn from_vec_unchecked(v: Vec<u8>) -> CString {
        let mut inner = v;
        inner.push(0);
        CString { inner }
    }

    pub unsafe fn from_vec_with_nul_unchecked(v: Vec<u8>) -> CString {
        CString { inner: v }
    }

    pub fn from_vec_with_nul(v: Vec<u8>) -> Result<CString, FromVecWithNulError> {
        match v.iter().position(|b| *b == 0) {
            Some(at) if at + 1 == v.len() => Ok(CString { inner: v }),
            Some(at) => Err(FromVecWithNulError { error_kind: FromBytesWithNulErrorKind::InteriorNul(at), bytes: v }),
            None => Err(FromVecWithNulError { error_kind: FromBytesWithNulErrorKind::NotNulTerminated, bytes: v }),
        }
    }

    pub fn into_raw(self) -> *mut c_char {
        let mut v = std::mem::ManuallyDrop::new(self.inner);
        v.as_mut_ptr() as *mut c_char
    }

    pub unsafe fn from_raw(p: *mut c_char) -> CString {
        let p = p as *mut u8;
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        CString { inner: Vec::from_raw_parts(p, n + 1, n + 1) }
    }

    pub fn into_string(self) -> Result<String, IntoStringError> {
        match String::from_utf8(self.as_bytes().to_vec()) {
            Ok(s) => Ok(s),
            Err(e) => Err(IntoStringError { error: e.utf8_error(), inner: self }),
        }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        let mut v = self.inner;
        v.pop();
        v
    }

    pub fn into_bytes_with_nul(self) -> Vec<u8> {
        self.inner
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.inner[..self.inner.len() - 1]
    }

    pub fn as_bytes_with_nul(&self) -> &[u8] {
        &self.inner
    }

    pub fn as_c_str(&self) -> &CStr {
        &CStr { all: &self.inner }
    }

    pub fn into_boxed_c_str(self) -> Box<CStr> {
        Box::new(CStr { all: self.inner.leak() })
    }
}

#[cfg(low)]
impl std::ops::Deref for CString {
    type Target = CStr;
    fn deref(&self) -> &CStr {
        &CStr { all: &self.inner }
    }
}

#[cfg(low)]
impl fmt::Debug for CString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        show_c(self.as_bytes(), f)
    }
}

#[cfg(low)]
impl Default for &CStr {
    fn default() -> Self {
        c""
    }
}

#[cfg(low)]
impl Default for CString {
    fn default() -> CString {
        CString { inner: vec![0] }
    }
}

#[cfg(low)]
impl From<&CStr> for CString {
    fn from(s: &CStr) -> CString {
        s.to_owned()
    }
}

#[cfg(low)]
impl From<Box<CStr>> for CString {
    fn from(s: Box<CStr>) -> CString {
        s.to_owned()
    }
}

#[cfg(low)]
impl From<CString> for Box<CStr> {
    fn from(s: CString) -> Box<CStr> {
        s.into_boxed_c_str()
    }
}

#[cfg(low)]
impl From<&CStr> for Box<CStr> {
    fn from(s: &CStr) -> Box<CStr> {
        s.to_owned().into_boxed_c_str()
    }
}

#[cfg(low)]
impl std::ops::Index<std::ops::RangeFull> for CString {
    type Output = CStr;
    fn index(&self, _r: std::ops::RangeFull) -> &CStr {
        self
    }
}

impl std::ops::Index<std::ops::RangeFrom<usize>> for CStr {
    type Output = CStr;
    #[track_caller]
    fn index(&self, r: std::ops::RangeFrom<usize>) -> &CStr {
        if r.start >= self.all.len() {
            panic!("index out of bounds: the len is {} but the index is {}", self.all.len(), r.start);
        }
        &CStr { all: &self.all[r.start..] }
    }
}

#[cfg(low)]
impl std::str::FromStr for CString {
    type Err = NulError;
    fn from_str(s: &str) -> Result<CString, NulError> {
        CString::new(s)
    }
}

impl AsRef<CStr> for CString {
    fn as_ref(&self) -> &CStr {
        &CStr { all: &self.inner }
    }
}

#[cfg(low)]
impl NulError {
    pub fn nul_position(&self) -> usize {
        self.0
    }

    pub fn into_vec(self) -> Vec<u8> {
        self.1
    }
}

#[cfg(low)]
impl fmt::Display for NulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "nul byte found in provided data at position: {}", self.0)
    }
}

#[cfg(low)]
impl std::error::Error for NulError {}

#[cfg(low)]
impl From<NulError> for io::Error {
    fn from(_: NulError) -> io::Error {
        io::plain_error(io::ErrorKind::InvalidInput, "data provided contains a nul byte")
    }
}

#[cfg(low)]
impl fmt::Display for FromBytesWithNulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FromBytesWithNulError::InteriorNul { position } => write!(f, "data provided contains an interior nul byte at byte position {}", position),
            FromBytesWithNulError::NotNulTerminated => f.write_str("data provided is not nul terminated"),
        }
    }
}

#[cfg(low)]
impl std::error::Error for FromBytesWithNulError {}

#[cfg(low)]
impl fmt::Display for FromBytesUntilNulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("data provided does not contain a nul")
    }
}

#[cfg(low)]
impl std::error::Error for FromBytesUntilNulError {}

#[cfg(low)]
impl FromVecWithNulError {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

#[cfg(low)]
impl fmt::Display for FromVecWithNulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.error_kind {
            FromBytesWithNulErrorKind::InteriorNul(at) => write!(f, "data provided contains an interior nul byte at pos {}", at),
            FromBytesWithNulErrorKind::NotNulTerminated => f.write_str("data provided is not nul terminated"),
        }
    }
}

#[cfg(low)]
impl std::error::Error for FromVecWithNulError {}

#[cfg(low)]
impl IntoStringError {
    pub fn into_cstring(self) -> CString {
        self.inner
    }

    pub fn utf8_error(&self) -> std::str::Utf8Error {
        self.error.clone()
    }
}

#[cfg(low)]
impl fmt::Display for IntoStringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("C string contained non-utf8 bytes")
    }
}

#[cfg(low)]
impl std::error::Error for IntoStringError {}

// ---- functions that take any number of arguments ----

#[cfg(low)]
pub struct VaList;

#[cfg(low)]
impl VaList {
    #[rb("$0.next_arg($L0)")]
    pub unsafe fn next_arg<T>(&mut self) -> T;
}

#[cfg(low)]
impl Clone for VaList {
    #[rb("$0.deep_dup")]
    fn clone(&self) -> Self;
}
