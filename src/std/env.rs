use std::error;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, check};
use std::path::{Path, PathBuf};

pub mod consts {
    #[rb("Rust::OS")]
    fn os() -> &'static str;
    #[rb("Rust::ARCH")]
    fn arch() -> &'static str;

    pub static OS: &str = os();
    pub static ARCH: &str = arch();
    pub const FAMILY: &str = "unix";
    pub const DLL_PREFIX: &str = "lib";
    pub static DLL_EXTENSION: &str = if OS == "macos" { "dylib" } else { "so" };
    pub static DLL_SUFFIX: &str = if OS == "macos" { ".dylib" } else { ".so" };
    pub const EXE_SUFFIX: &str = "";
    pub const EXE_EXTENSION: &str = "";
}

// ---- arguments ----

#[rb("Rust::Sys.args")]
fn argv() -> Vec<OsString>;

pub struct Args {
    inner: ArgsOs,
}

pub struct ArgsOs {
    inner: std::vec::IntoIter<OsString>,
}

pub fn args() -> Args {
    Args { inner: args_os() }
}

pub fn args_os() -> ArgsOs {
    ArgsOs { inner: argv().into_iter() }
}

impl Iterator for Args {
    type Item = String;
    #[at("std/src/env.rs:937:51")]
    fn next(&mut self) -> Option<String> {
        self.inner.next().map(|s| s.into_string().unwrap())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl ExactSizeIterator for Args {
    fn len(&self) -> usize {
        self.inner.len()
    }
}

impl DoubleEndedIterator for Args {
    #[at("std/src/env.rs:973:56")]
    fn next_back(&mut self) -> Option<String> {
        self.inner.next_back().map(|s| s.into_string().unwrap())
    }
}

impl Iterator for ArgsOs {
    type Item = OsString;
    fn next(&mut self) -> Option<OsString> {
        self.inner.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl ExactSizeIterator for ArgsOs {
    fn len(&self) -> usize {
        self.inner.len()
    }
}

impl DoubleEndedIterator for ArgsOs {
    fn next_back(&mut self) -> Option<OsString> {
        self.inner.next_back()
    }
}

impl fmt::Debug for Args {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Args {{ inner: {:?} }}", self.inner.inner.as_slice())
    }
}

impl fmt::Debug for ArgsOs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ArgsOs {{ inner: {:?} }}", self.inner.as_slice())
    }
}

// ---- variables ----

#[rb("Rust::Sys.getenv($1)")]
fn getenv(key: &OsStr) -> Option<OsString>;
#[rb("Rust::Sys.setenv($1, $2)")]
fn setenv(key: &OsStr, value: Option<&OsStr>) -> Result<(), i32>;
#[rb("Rust::Sys.environ")]
fn environ() -> Vec<(OsString, OsString)>;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum VarError {
    NotPresent,
    NotUnicode(OsString),
}

impl fmt::Display for VarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VarError::NotPresent => f.write_str("environment variable not found"),
            VarError::NotUnicode(s) => write!(f, "environment variable was not valid unicode: {:?}", s),
        }
    }
}

impl error::Error for VarError {}

pub fn var<K: AsRef<OsStr>>(key: K) -> Result<String, VarError> {
    match getenv(key.as_ref()) {
        Some(s) => s.into_string().map_err(|s| VarError::NotUnicode(s)),
        None => Err(VarError::NotPresent),
    }
}

pub fn var_os<K: AsRef<OsStr>>(key: K) -> Option<OsString> {
    getenv(key.as_ref())
}

#[at("std/src/env.rs:364:9")]
pub fn set_var<K: AsRef<OsStr>, V: AsRef<OsStr>>(key: K, value: V) {
    let (key, value) = (key.as_ref(), value.as_ref());
    if let Err(e) = check(setenv(key, Some(value))) {
        panic!("failed to set environment variable `{:?}` to `{:?}`: {}", key, value, e);
    }
}

#[at("std/src/env.rs:435:29")]
pub fn remove_var<K: AsRef<OsStr>>(key: K) {
    let key = key.as_ref();
    if let Err(e) = check(setenv(key, None)) {
        panic!("failed to remove environment variable `{:?}`: {}", key, e);
    }
}

struct Listed<'a>(&'a [(OsString, OsString)]);

impl fmt::Debug for Listed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.0).finish()
    }
}

impl fmt::Debug for Vars {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vars").field("inner", &Listed(self.inner.inner.as_slice())).finish()
    }
}

impl fmt::Debug for VarsOs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VarsOs").field("inner", &Listed(self.inner.as_slice())).finish()
    }
}

pub struct Vars {
    inner: VarsOs,
}

pub struct VarsOs {
    inner: std::vec::IntoIter<(OsString, OsString)>,
}

pub fn vars() -> Vars {
    Vars { inner: vars_os() }
}

pub fn vars_os() -> VarsOs {
    VarsOs { inner: environ().into_iter() }
}

impl Iterator for Vars {
    type Item = (String, String);
    #[at("std/src/env.rs:170:83")]
    fn next(&mut self) -> Option<(String, String)> {
        self.inner.next().map(|(a, b)| (a.into_string().unwrap(), b.into_string().unwrap()))
    }
}

impl Iterator for VarsOs {
    type Item = (OsString, OsString);
    fn next(&mut self) -> Option<(OsString, OsString)> {
        self.inner.next()
    }
}

// ---- directories ----

#[rb("Rust::Sys.getcwd")]
fn getcwd() -> Result<PathBuf, i32>;
#[rb("Rust::Sys.chdir($1)")]
fn chdir(path: &Path) -> Result<(), i32>;
#[rb("Rust::Sys.tmpdir")]
fn tmpdir() -> PathBuf;
#[rb("Rust::Sys.home")]
fn home() -> Option<PathBuf>;
#[rb("Rust::Sys.program")]
fn program() -> PathBuf;

pub fn current_dir() -> io::Result<PathBuf> {
    check(getcwd())
}

pub fn set_current_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    check(chdir(path.as_ref()))
}

pub fn temp_dir() -> PathBuf {
    tmpdir()
}

pub fn home_dir() -> Option<PathBuf> {
    home()
}

pub fn current_exe() -> io::Result<PathBuf> {
    Ok(program())
}

pub struct SplitPaths<'a> {
    rest: Option<&'a OsStr>,
}

#[rb("Rust::Sys.split_path($1)")]
fn split_path(s: &OsStr) -> (&OsStr, Option<&OsStr>);

pub fn split_paths<T: AsRef<OsStr> + ?Sized>(unparsed: &T) -> SplitPaths<'_> {
    SplitPaths { rest: Some(unparsed.as_ref()) }
}

impl Iterator for SplitPaths<'_> {
    type Item = PathBuf;
    fn next(&mut self) -> Option<PathBuf> {
        let (first, rest) = split_path(self.rest?);
        self.rest = rest;
        Some(PathBuf::from(first))
    }
}

#[derive(Debug)]
pub struct JoinPathsError {
    inner: JoinPathsErrorInner,
}

struct JoinPathsErrorInner;

// In the real one it is a type of the same name.
impl fmt::Debug for JoinPathsErrorInner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JoinPathsError")
    }
}

impl fmt::Display for JoinPathsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("path segment contains separator `:`")
    }
}

impl error::Error for JoinPathsError {}

pub fn join_paths<I: IntoIterator<Item = T>, T: AsRef<OsStr>>(paths: I) -> Result<OsString, JoinPathsError> {
    let mut joined = OsString::new();
    for (i, path) in paths.into_iter().enumerate() {
        let path = path.as_ref();
        if i > 0 {
            joined.push(":");
        }
        if path.as_encoded_bytes().contains(&b':') {
            return Err(JoinPathsError { inner: JoinPathsErrorInner });
        }
        joined.push(path);
    }
    Ok(joined)
}
