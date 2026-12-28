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

pub mod os_str {
    pub use super::Display;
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
    #[rb("Rust.capacity($0, $0.bytesize, 8)")]
    pub fn capacity(&self) -> usize;
    #[rb("Rust.reserve($0, $1)")]
    pub fn reserve(&mut self, n: usize);
    #[rb("Rust.reserve($0, $1)")]
    pub fn reserve_exact(&mut self, n: usize);
    #[rb("Rust.shrink($0)")]
    pub fn shrink_to_fit(&mut self);
    #[rb("Rust.shrink($0, $1)")]
    pub fn shrink_to(&mut self, n: usize);
    #[rb("Ok[Rust.reserve($0, $1)]")]
    pub fn try_reserve(&mut self, n: usize) -> Result<(), TryReserveError>;
    #[rb("Ok[Rust.reserve($0, $1)]")]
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

impl<P: AsRef<OsStr>> FromIterator<P> for OsString {
    fn from_iter<I: IntoIterator<Item = P>>(iter: I) -> OsString {
        let mut out = OsString::new();
        for p in iter {
            out.push(p);
        }
        out
    }
}

impl<P: AsRef<OsStr>> Extend<P> for OsString {
    fn extend<I: IntoIterator<Item = P>>(&mut self, iter: I) {
        for p in iter {
            self.push(p);
        }
    }
}

impl fmt::Write for OsString {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push(s);
        Ok(())
    }
}

use std::path::PathBuf;
