use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io;

pub const MAIN_SEPARATOR: char = '/';
pub const MAIN_SEPARATOR_STR: &str = "/";

pub const fn is_separator(c: char) -> bool {
    c == '/'
}

#[rb("$1.absolute")]
fn make_absolute(path: &Path) -> Result<PathBuf, i32>;

pub fn absolute<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    make_absolute(path.as_ref()).map_err(|_| io::plain_error(io::ErrorKind::InvalidInput, "cannot make an empty path absolute"))
}

// Both are Rust::Path in runtime/os.rb: a string that compares by its components.
pub struct Path;
pub struct PathBuf;

// Only the parts count, not what separates them.
impl std::hash::Hash for Path {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let bytes = self.as_os_str().as_encoded_bytes();
        let mut start = 0;
        let mut lengths: usize = 0;
        for i in 0..bytes.len() {
            if bytes[i] == b'/' {
                if i > start {
                    lengths = lengths.wrapping_add(i - start).rotate_right(2);
                    h.write(&bytes[start..i]);
                }
                start = i + 1;
                if bytes.len() > start && bytes[start] == b'.' && (bytes.len() == start + 1 || bytes[start + 1] == b'/') {
                    start += 1;
                }
            }
        }
        if start < bytes.len() {
            lengths = lengths.wrapping_add(bytes.len() - start).rotate_right(2);
            h.write(&bytes[start..]);
        }
        h.write_usize(lengths);
    }
}

impl std::hash::Hash for PathBuf {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.as_path().hash(h)
    }
}

// ---- components ----

#[derive(Copy, Clone, Debug, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum Prefix<'a> {
    Verbatim(&'a OsStr),
    VerbatimUNC(&'a OsStr, &'a OsStr),
    VerbatimDisk(u8),
    DeviceNS(&'a OsStr),
    UNC(&'a OsStr, &'a OsStr),
    Disk(u8),
}

impl Prefix<'_> {
    pub fn is_verbatim(&self) -> bool {
        matches!(self, Prefix::Verbatim(_) | Prefix::VerbatimDisk(_) | Prefix::VerbatimUNC(_, _))
    }
}

// Only Windows paths have one.
#[derive(Copy, Clone, Debug, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct PrefixComponent<'a> {
    raw: &'a OsStr,
    parsed: Prefix<'a>,
}

impl<'a> PrefixComponent<'a> {
    pub fn kind(&self) -> Prefix<'a> {
        self.parsed
    }

    pub fn as_os_str(&self) -> &'a OsStr {
        self.raw
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Component<'a> {
    Prefix(PrefixComponent<'a>),
    RootDir,
    CurDir,
    ParentDir,
    Normal(&'a OsStr),
}

impl<'a> Component<'a> {
    pub fn as_os_str(self) -> &'a OsStr {
        match self {
            Component::Prefix(p) => p.as_os_str(),
            Component::RootDir => OsStr::new("/"),
            Component::CurDir => OsStr::new("."),
            Component::ParentDir => OsStr::new(".."),
            Component::Normal(path) => path,
        }
    }
}

impl AsRef<OsStr> for Component<'_> {
    fn as_ref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl AsRef<Path> for Component<'_> {
    fn as_ref(&self) -> &Path {
        Path::new(self.as_os_str())
    }
}

// The byte ranges of the components from `front` up to `back` are the ones still to come.
#[derive(Clone)]
pub struct Components<'a> {
    path: &'a Path,
    parts: Vec<(usize, usize)>,
    front: usize,
    back: usize,
}

#[rb("$1.part($2)")]
fn part(path: &Path, range: (usize, usize)) -> &OsStr;
#[rb("Rust::Path[$1.part(Tuple[$2, $3])]")]
fn between(path: &Path, from: usize, to: usize) -> &Path;
#[rb("$1.parts")]
fn parts(path: &Path) -> Vec<(usize, usize)>;

impl<'a> Components<'a> {
    fn at(&self, i: usize) -> Component<'a> {
        let text = part(self.path, self.parts[i]);
        if text == "/" {
            Component::RootDir
        } else if text == "." {
            Component::CurDir
        } else if text == ".." {
            Component::ParentDir
        } else {
            Component::Normal(text)
        }
    }

    pub fn as_path(&self) -> &'a Path {
        if self.front == self.back {
            return Path::new("");
        }
        between(self.path, self.parts[self.front].0, self.parts[self.back - 1].1)
    }
}

impl<'a> Iterator for Components<'a> {
    type Item = Component<'a>;
    fn next(&mut self) -> Option<Component<'a>> {
        if self.front == self.back {
            return None;
        }
        self.front += 1;
        Some(self.at(self.front - 1))
    }
}

impl<'a> DoubleEndedIterator for Components<'a> {
    fn next_back(&mut self) -> Option<Component<'a>> {
        if self.front == self.back {
            return None;
        }
        self.back -= 1;
        Some(self.at(self.back))
    }
}

impl AsRef<Path> for Components<'_> {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl PartialEq for Components<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.as_path() == other.as_path()
    }
}

impl Eq for Components<'_> {}

impl PartialOrd for Components<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.as_path().cmp(other.as_path()))
    }
}

impl Ord for Components<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_path().cmp(other.as_path())
    }
}

impl fmt::Debug for Components<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all: Vec<Component> = self.clone().collect();
        f.debug_tuple("Components").field(&all).finish()
    }
}

#[derive(Clone)]
pub struct Iter<'a> {
    inner: Components<'a>,
}

impl<'a> Iter<'a> {
    pub fn as_path(&self) -> &'a Path {
        self.inner.as_path()
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = &'a OsStr;
    fn next(&mut self) -> Option<&'a OsStr> {
        self.inner.next().map(|c| c.as_os_str())
    }
}

impl<'a> DoubleEndedIterator for Iter<'a> {
    fn next_back(&mut self) -> Option<&'a OsStr> {
        self.inner.next_back().map(|c| c.as_os_str())
    }
}

impl AsRef<Path> for Iter<'_> {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl fmt::Debug for Iter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all: Vec<&OsStr> = self.clone().collect();
        f.debug_tuple("Iter").field(&all).finish()
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Ancestors<'a> {
    next: Option<&'a Path>,
}

impl<'a> Iterator for Ancestors<'a> {
    type Item = &'a Path;
    fn next(&mut self) -> Option<&'a Path> {
        let next = self.next;
        self.next = next.and_then(|p| p.parent());
        next
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripPrefixError(());

impl fmt::Display for StripPrefixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad("prefix not found")
    }
}

impl std::error::Error for StripPrefixError {}

pub struct Display<'a> {
    path: &'a Path,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.path.to_string_lossy())
    }
}

impl fmt::Debug for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.path, f)
    }
}

// ---- Path ----

// "a.tar.gz" is "a.tar" and "gz"; the first of them is missing when there is no dot.
#[rb("Rust::Sys.split_at_last_dot($1)")]
fn split_at_last_dot(name: &OsStr) -> (Option<&OsStr>, Option<&OsStr>);
#[rb("Rust::Sys.before_first_dot($1)")]
fn before_first_dot(name: &OsStr) -> &OsStr;

impl Path {
    pub const fn new<S: AsRef<OsStr> + ?Sized>(s: &S) -> &Path {
        wrap(s.as_ref())
    }

    #[rb("$0.s")]
    pub fn as_os_str(&self) -> &OsStr;
    #[rb("$0.s")]
    pub fn as_mut_os_str(&mut self) -> &mut OsStr;
    #[rb("Rust::Sys.utf8($0.s)")]
    pub fn to_str(&self) -> Option<&str>;
    #[rb("Rust::Sys.lossy($0.s)")]
    pub fn to_string_lossy(&self) -> Cow<'_, str>;
    #[rb("$0.deep_dup")]
    pub fn to_path_buf(&self) -> PathBuf;
    #[rb("$0")]
    pub fn into_path_buf(self) -> PathBuf;
    #[rb("$0.root?")]
    pub fn is_absolute(&self) -> bool;
    #[rb("!$0.root?")]
    pub fn is_relative(&self) -> bool;
    #[rb("$0.root?")]
    pub fn has_root(&self) -> bool;
    #[rb("$0.s.empty?")]
    pub fn is_empty(&self) -> bool;

    pub fn parent(&self) -> Option<&Path> {
        let mut comps = self.components();
        match comps.next_back()? {
            Component::Normal(_) | Component::CurDir | Component::ParentDir => Some(comps.as_path()),
            _ => None,
        }
    }

    pub fn ancestors(&self) -> Ancestors<'_> {
        Ancestors { next: Some(self) }
    }

    pub fn file_name(&self) -> Option<&OsStr> {
        match self.components().next_back()? {
            Component::Normal(p) => Some(p),
            _ => None,
        }
    }

    pub fn strip_prefix<P: AsRef<Path>>(&self, base: P) -> Result<&Path, StripPrefixError> {
        let base = base.as_ref();
        if !self.starts_with(base) {
            return Err(StripPrefixError(()));
        }
        let mut comps = self.components();
        comps.front = base.components().count();
        Ok(comps.as_path())
    }

    pub fn trim_prefix<P: AsRef<Path>>(&self, base: P) -> &Path {
        self.strip_prefix(base).unwrap_or(self)
    }

    pub fn starts_with<P: AsRef<Path>>(&self, base: P) -> bool {
        let mut mine = self.components();
        base.as_ref().components().all(|c| mine.next() == Some(c))
    }

    pub fn ends_with<P: AsRef<Path>>(&self, child: P) -> bool {
        let mut mine = self.components();
        child.as_ref().components().rev().all(|c| mine.next_back() == Some(c))
    }

    pub fn file_stem(&self) -> Option<&OsStr> {
        let (before, after) = split_at_last_dot(self.file_name()?);
        before.or(after)
    }

    pub fn file_prefix(&self) -> Option<&OsStr> {
        self.file_name().map(|n| before_first_dot(n))
    }

    pub fn extension(&self) -> Option<&OsStr> {
        let (before, after) = split_at_last_dot(self.file_name()?);
        before.and(after)
    }

    pub fn join<P: AsRef<Path>>(&self, path: P) -> PathBuf {
        let mut buf = self.to_path_buf();
        buf.push(path);
        buf
    }

    pub fn with_file_name<S: AsRef<OsStr>>(&self, file_name: S) -> PathBuf {
        let mut buf = self.to_path_buf();
        buf.set_file_name(file_name);
        buf
    }

    pub fn with_extension<S: AsRef<OsStr>>(&self, extension: S) -> PathBuf {
        // `..a` without its extension is `..`, which has no name to put a new one on.
        let extension = extension.as_ref();
        let mut buf = match self.extension() {
            None => self.to_path_buf(),
            Some(old) => {
                let bytes = self.as_os_str().as_encoded_bytes();
                PathBuf::from(unsafe { OsStr::from_encoded_bytes_unchecked(&bytes[..bytes.len() - old.len()]) }.to_os_string())
            }
        };
        buf.set_extension(extension);
        buf
    }

    pub fn with_added_extension<S: AsRef<OsStr>>(&self, extension: S) -> PathBuf {
        let mut buf = self.to_path_buf();
        buf.add_extension(extension);
        buf
    }

    pub fn components(&self) -> Components<'_> {
        let parts = parts(self);
        let back = parts.len();
        Components { path: self, parts, front: 0, back }
    }

    pub fn iter(&self) -> Iter<'_> {
        Iter { inner: self.components() }
    }

    pub fn display(&self) -> Display<'_> {
        Display { path: self }
    }
}

#[rb("Rust::Path[$1]")]
fn wrap(s: &OsStr) -> &Path;
#[rb("$1.cut($2)")]
fn cut(path: &mut PathBuf, len: usize);
#[rb("$1.join!($2)")]
fn append(path: &mut PathBuf, other: &Path);

impl PathBuf {
    #[rb("Rust::Path[+\"\"]")]
    pub const fn new() -> PathBuf;
    #[rb("$C(Rust::Path[+\"\"], $1)")]
    pub fn with_capacity(capacity: usize) -> PathBuf;
    #[rb("$0")]
    pub fn as_path(&self) -> &Path;
    #[rb("$0")]
    pub fn leak<'a>(self) -> &'a mut Path;
    #[rb("$0")]
    pub fn into_boxed_path(self) -> Box<Path>;
    #[rb("$0.s")]
    pub fn as_mut_os_string(&mut self) -> &mut OsString;
    #[rb("$0.s")]
    pub fn into_os_string(self) -> OsString;
    #[rb("Rust.capacity($0.s, 1)")]
    pub fn capacity(&self) -> usize;
    #[rb("$0.s.clear")]
    pub fn clear(&mut self);
    #[rb("Rust.reserve($0.s, $1, $B)")]
    pub fn reserve(&mut self, n: usize);
    #[rb("Rust.reserve($0.s, $1, $B)")]
    pub fn reserve_exact(&mut self, n: usize);
    #[rb("Rust.shrink($0.s)")]
    pub fn shrink_to_fit(&mut self);
    #[rb("Rust.shrink($0.s, $1)")]
    pub fn shrink_to(&mut self, n: usize);
    #[rb("Rust.try_reserve($0.s, $1, $B)")]
    pub fn try_reserve(&mut self, n: usize) -> Result<(), TryReserveError>;
    #[rb("Rust.try_reserve($0.s, $1, $B)")]
    pub fn try_reserve_exact(&mut self, n: usize) -> Result<(), TryReserveError>;

    pub fn into_string(self) -> Result<String, PathBuf> {
        self.into_os_string().into_string().map_err(|s| PathBuf::from(s))
    }

    pub fn push<P: AsRef<Path>>(&mut self, path: P) {
        append(self, path.as_ref());
    }

    pub fn pop(&mut self) -> bool {
        match self.parent().map(|p| p.as_os_str().len()) {
            Some(len) => {
                cut(self, len);
                true
            }
            None => false,
        }
    }

    pub fn set_file_name<S: AsRef<OsStr>>(&mut self, file_name: S) {
        if self.file_name().is_some() {
            self.pop();
        }
        self.push(Path::new(file_name.as_ref()));
    }

    pub fn set_extension<S: AsRef<OsStr>>(&mut self, extension: S) -> bool {
        let extension = extension.as_ref();
        check_extension(extension);
        let stem = match self.file_stem() {
            None => return false,
            Some(stem) => stem.to_os_string(),
        };
        self.replace_name(stem, extension)
    }

    pub fn add_extension<S: AsRef<OsStr>>(&mut self, extension: S) -> bool {
        let extension = extension.as_ref();
        check_extension(extension);
        let name = match self.file_name() {
            None => return false,
            Some(name) => name.to_os_string(),
        };
        if extension.is_empty() {
            return true;
        }
        self.replace_name(name, extension)
    }

    // Everything after the old file name, such as a trailing slash, goes too.
    fn replace_name(&mut self, name: OsString, extension: &OsStr) -> bool {
        let mut name = name;
        if !extension.is_empty() {
            name.push(".");
            name.push(extension);
        }
        let last = *parts(self).last().unwrap();
        cut(self, last.0);
        self.as_mut_os_string().push(&name);
        true
    }
}

#[at("std/src/path.rs:386:13")]
fn check_extension(extension: &OsStr) {
    if extension.as_encoded_bytes().contains(&b'/') {
        panic!("extension cannot contain path separators: {:?}", extension);
    }
}

impl std::ops::Deref for PathBuf {
    type Target = Path;
    #[rb("$0")]
    fn deref(&self) -> &Path;
}

impl ToOwned for Path {
    type Owned = PathBuf;
    #[rb("$0.deep_dup")]
    fn to_owned(&self) -> PathBuf;
}

impl Default for PathBuf {
    fn default() -> PathBuf {
        PathBuf::new()
    }
}

impl From<String> for PathBuf {
    #[rb("Rust::Path[$1]")]
    fn from(s: String) -> PathBuf;
}

impl From<OsString> for PathBuf {
    #[rb("Rust::Path[$1]")]
    fn from(s: OsString) -> PathBuf;
}

impl<'a> From<Cow<'a, Path>> for PathBuf {
    fn from(p: Cow<'a, Path>) -> PathBuf {
        p.into_owned()
    }
}

impl<'a> From<Cow<'a, OsStr>> for OsString {
    fn from(s: Cow<'a, OsStr>) -> OsString {
        s.into_owned()
    }
}

impl<T: ?Sized + AsRef<OsStr>> From<&T> for PathBuf {
    fn from(s: &T) -> PathBuf {
        PathBuf::from(s.as_ref().to_os_string())
    }
}

impl std::str::FromStr for PathBuf {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<PathBuf, std::convert::Infallible> {
        Ok(PathBuf::from(s))
    }
}

impl<P: AsRef<Path>> FromIterator<P> for PathBuf {
    fn from_iter<I: IntoIterator<Item = P>>(iter: I) -> PathBuf {
        let mut buf = PathBuf::new();
        for p in iter {
            buf.push(p);
        }
        buf
    }
}

impl<P: AsRef<Path>> Extend<P> for PathBuf {
    fn extend<I: IntoIterator<Item = P>>(&mut self, iter: I) {
        for p in iter {
            self.push(p);
        }
    }
}

impl<'a> IntoIterator for &'a Path {
    type Item = &'a OsStr;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a PathBuf {
    type Item = &'a OsStr;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}
