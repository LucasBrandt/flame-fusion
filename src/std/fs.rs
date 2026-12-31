use std::error;
use std::ffi::OsString;
use std::fmt;
use std::io::{self, check, close, plain_error, ErrorKind, Handle, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// ---- whole files ----

#[rb("Rust::Sys.read_file($1)")]
fn read_file(path: &Path) -> Result<Vec<u8>, i32>;
#[rb("Rust::Sys.read_text($1)")]
fn read_text(path: &Path) -> Result<Option<String>, i32>;
#[rb("Rust::Sys.write_file($1, $2)")]
fn write_file(path: &Path, bytes: &[u8]) -> Result<(), i32>;

pub fn read<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    check(read_file(path.as_ref()))
}

pub fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String> {
    check(read_text(path.as_ref()))?.ok_or(io::not_utf8())
}

pub fn write<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> io::Result<()> {
    check(write_file(path.as_ref(), contents.as_ref()))
}

// ---- File ----

pub struct File {
    handle: Handle,
}

#[rb("Rust::Sys.open($1, $2, $3)")]
fn open(path: &Path, flags: i32, mode: u32) -> Result<Handle, i32>;
#[rb("Rust::Sys.sync($1, $2)")]
fn sync(h: &Handle, metadata: bool) -> Result<(), i32>;
#[rb("$1.tty?")]
fn is_tty(h: &Handle) -> bool;
#[rb("Rust::Sys.flock($1, $2)")]
fn flock(h: &Handle, how: &str) -> Result<bool, i32>;
#[rb("Rust::Sys.truncate($1, $2)")]
fn truncate(h: &Handle, size: u64) -> Result<(), i32>;
#[rb("Rust::Sys.seek($1, $2, $3)")]
fn seek(h: &Handle, offset: i64, whence: i32) -> Result<u64, i32>;
#[rb("Rust::Sys.pread($1, $2, $3)")]
fn pread(h: &Handle, n: usize, offset: u64) -> Result<Vec<u8>, i32>;
#[rb("Rust::Sys.pwrite($1, $2, $3)")]
fn pwrite(h: &Handle, bytes: &[u8], offset: u64) -> Result<usize, i32>;
#[rb("Rust::Sys.describe_file($1)")]
fn describe(h: &Handle) -> String;

impl File {
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<File> {
        OpenOptions::new().read(true).open(path)
    }

    pub fn create<P: AsRef<Path>>(path: P) -> io::Result<File> {
        OpenOptions::new().write(true).create(true).truncate(true).open(path)
    }

    pub fn create_new<P: AsRef<Path>>(path: P) -> io::Result<File> {
        OpenOptions::new().read(true).write(true).create_new(true).open(path)
    }

    pub fn options() -> OpenOptions {
        OpenOptions::new()
    }

    pub(crate) fn handle(&self) -> &Handle {
        &self.handle
    }

    pub fn sync_all(&self) -> io::Result<()> {
        check(sync(&self.handle, true))
    }

    pub fn sync_data(&self) -> io::Result<()> {
        check(sync(&self.handle, false))
    }

    pub fn lock(&self) -> io::Result<()> {
        check(flock(&self.handle, "exclusive")).map(|_| ())
    }

    pub fn lock_shared(&self) -> io::Result<()> {
        check(flock(&self.handle, "shared")).map(|_| ())
    }

    pub fn try_lock(&self) -> Result<(), TryLockError> {
        match check(flock(&self.handle, "try exclusive")) {
            Ok(true) => Ok(()),
            Ok(false) => Err(TryLockError::WouldBlock),
            Err(e) => Err(TryLockError::Error(e)),
        }
    }

    pub fn try_lock_shared(&self) -> Result<(), TryLockError> {
        match check(flock(&self.handle, "try shared")) {
            Ok(true) => Ok(()),
            Ok(false) => Err(TryLockError::WouldBlock),
            Err(e) => Err(TryLockError::Error(e)),
        }
    }

    pub fn unlock(&self) -> io::Result<()> {
        check(flock(&self.handle, "unlock")).map(|_| ())
    }

    pub fn set_len(&self, size: u64) -> io::Result<()> {
        check(truncate(&self.handle, size))
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        Ok(Metadata { st: check(fstat(&self.handle))? })
    }

    pub fn try_clone(&self) -> io::Result<File> {
        Ok(File { handle: check(io::duplicate(&self.handle))? })
    }

    pub fn set_permissions(&self, perm: Permissions) -> io::Result<()> {
        check(fchmod(&self.handle, perm.mode))
    }

    pub fn set_times(&self, times: FileTimes) -> io::Result<()> {
        check(futimes(&self.handle, true, nanos(times.accessed), nanos(times.modified), nanos(times.created)))
    }

    pub fn set_modified(&self, time: SystemTime) -> io::Result<()> {
        self.set_times(FileTimes::new().set_modified(time))
    }

    fn move_to(&self, pos: SeekFrom) -> io::Result<u64> {
        check(match pos {
            SeekFrom::Start(n) => seek(&self.handle, n as i64, 0),
            SeekFrom::Current(n) => seek(&self.handle, n, 1),
            SeekFrom::End(n) => seek(&self.handle, n, 2),
        })
    }

    pub(crate) fn read_from(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        let bytes = check(pread(&self.handle, buf.len(), offset))?;
        buf[..bytes.len()].copy_from_slice(&bytes);
        Ok(bytes.len())
    }

    pub(crate) fn write_to(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        check(pwrite(&self.handle, buf, offset))
    }
}

impl Drop for File {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&describe(&self.handle))
    }
}

impl io::IsTerminal for File {
    fn is_terminal(&self) -> bool {
        is_tty(&self.handle)
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        io::read_into(&self.handle, buf)
    }

    fn read_vectored(&mut self, bufs: &mut [io::IoSliceMut<'_>]) -> io::Result<usize> {
        io::read_each(self, bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        io::read_rest(&self.handle, buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        io::append_to_string(buf, |b| self.read_to_end(b))
    }
}

impl Read for &File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        io::read_into(&self.handle, buf)
    }

    fn read_vectored(&mut self, bufs: &mut [io::IoSliceMut<'_>]) -> io::Result<usize> {
        io::read_each(self, bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        io::read_rest(&self.handle, buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        io::append_to_string(buf, |b| self.read_to_end(b))
    }
}

impl Write for File {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        io::write_from(&self.handle, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[io::IoSlice<'_>]) -> io::Result<usize> {
        io::write_each(self, bufs)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for &File {
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        self.write_all(args.as_bytes())
    }

    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        io::write_from(&self.handle, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[io::IoSlice<'_>]) -> io::Result<usize> {
        io::write_each(self, bufs)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for File {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.move_to(pos)
    }
}

impl Seek for &File {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.move_to(pos)
    }
}

pub enum TryLockError {
    Error(io::Error),
    WouldBlock,
}

impl fmt::Debug for TryLockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TryLockError::Error(e) => write!(f, "{:?}", e),
            TryLockError::WouldBlock => fmt::Debug::fmt("WouldBlock", f), // quotes and all
        }
    }
}

impl fmt::Display for TryLockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TryLockError::Error(_) => "lock acquisition failed due to I/O error",
            TryLockError::WouldBlock => "lock acquisition failed because the operation would block",
        })
    }
}

impl error::Error for TryLockError {}

impl From<TryLockError> for io::Error {
    fn from(e: TryLockError) -> io::Error {
        match e {
            TryLockError::Error(e) => e,
            TryLockError::WouldBlock => ErrorKind::WouldBlock.into(),
        }
    }
}

// ---- OpenOptions ----

#[derive(Clone)]
pub struct OpenOptions {
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    create_new: bool,
    custom_flags: i32,
    mode: u32,
}

#[rb("Rust::Sys.open_flags($1, $2, $3, $4, $5)")]
fn open_flags(read: bool, write: bool, append: bool, truncate: bool, create: &str) -> i32;

fn bad_options(why: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, why)
}

// Something that shows as text says.
struct Bare(String);

impl fmt::Debug for Bare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for OpenOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut inner = f.debug_tuple("OpenOptions");
        inner.field(&OptionsInside(self)).finish()
    }
}

struct OptionsInside<'a>(&'a OpenOptions);

impl fmt::Debug for OptionsInside<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let o = self.0;
        f.debug_struct("OpenOptions")
            .field("read", &o.read)
            .field("write", &o.write)
            .field("append", &o.append)
            .field("truncate", &o.truncate)
            .field("create", &o.create)
            .field("create_new", &o.create_new)
            .field("custom_flags", &o.custom_flags)
            .field("mode", &Bare(show_mode(o.mode)))
            .finish()
    }
}

impl OpenOptions {
    pub fn new() -> OpenOptions {
        OpenOptions { read: false, write: false, append: false, truncate: false, create: false, create_new: false, custom_flags: 0, mode: 0o666 }
    }

    pub fn read(&mut self, read: bool) -> &mut Self {
        self.read = read;
        self
    }

    pub fn write(&mut self, write: bool) -> &mut Self {
        self.write = write;
        self
    }

    pub fn append(&mut self, append: bool) -> &mut Self {
        self.append = append;
        self
    }

    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.truncate = truncate;
        self
    }

    pub fn create(&mut self, create: bool) -> &mut Self {
        self.create = create;
        self
    }

    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.create_new = create_new;
        self
    }

    pub(crate) fn set_unix_mode(&mut self, mode: u32) -> &mut Self {
        self.mode = mode;
        self
    }

    pub(crate) fn set_custom_flags(&mut self, flags: i32) -> &mut Self {
        self.custom_flags = flags;
        self
    }

    pub fn open<P: AsRef<Path>>(&self, path: P) -> io::Result<File> {
        let makes = self.create || self.create_new || self.truncate;
        if !self.write && !self.append {
            if makes {
                return Err(bad_options("creating or truncating a file requires write or append access"));
            }
            if !self.read {
                return Err(bad_options("must specify at least one of read, write, or append access"));
            }
        }
        if self.append && self.truncate && !self.create_new {
            return Err(bad_options("append and truncate cannot both be enabled"));
        }
        let create = if self.create_new {
            "new"
        } else if self.create {
            "yes"
        } else {
            "no"
        };
        let flags = open_flags(self.read, self.write, self.append, self.truncate && !self.create_new, create);
        Ok(File { handle: check(open(path.as_ref(), flags | self.custom_flags, self.mode))? })
    }
}

// ---- Metadata ----

#[derive(Clone, PartialEq)]
pub struct Stat {
    mode: u32,
    size: u64,
    modified: i128,
    accessed: i128,
    created: i128,
    changed: i128,
    dev: u64,
    ino: u64,
    nlink: u64,
    uid: u32,
    gid: u32,
    rdev: u64,
    blksize: u64,
    blocks: u64,
}

#[rb("Rust::Sys.stat($1, $2)")]
fn stat(path: &Path, follow: bool) -> Result<Stat, i32>;
#[rb("Rust::Sys.fstat($1)")]
fn fstat(h: &Handle) -> Result<Stat, i32>;
#[rb("Rust::Sys.fchmod($1, $2)")]
fn fchmod(h: &Handle, mode: u32) -> Result<(), i32>;
#[rb("Rust::Sys.set_times($1, $2, $3, $4, $5)")]
fn futimes(h: &Handle, follow: bool, accessed: Option<i128>, modified: Option<i128>, created: Option<i128>) -> Result<(), i32>;
#[rb("Rust::Sys.set_times($1, $2, $3, $4, $5)")]
fn utimes(path: &Path, follow: bool, accessed: Option<i128>, modified: Option<i128>, created: Option<i128>) -> Result<(), i32>;
#[rb("Rust::Sys.chmod($1, $2)")]
fn chmod(path: &Path, mode: u32) -> Result<(), i32>;

fn at(ns: i128) -> SystemTime {
    if ns >= 0 { UNIX_EPOCH + Duration::from_nanos_u128(ns as u128) } else { UNIX_EPOCH - Duration::from_nanos_u128(-ns as u128) }
}

fn since_epoch(t: SystemTime) -> i128 {
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i128,
        Err(e) => -(e.duration().as_nanos() as i128),
    }
}

#[derive(Clone)]
pub struct Metadata {
    st: Stat,
}

impl Metadata {
    pub fn file_type(&self) -> FileType {
        FileType { mode: self.st.mode & 0o170000 }
    }

    pub fn is_dir(&self) -> bool {
        self.file_type().is_dir()
    }

    pub fn is_file(&self) -> bool {
        self.file_type().is_file()
    }

    pub fn is_symlink(&self) -> bool {
        self.file_type().is_symlink()
    }

    pub fn len(&self) -> u64 {
        self.st.size
    }

    pub fn permissions(&self) -> Permissions {
        Permissions { mode: self.st.mode }
    }

    pub fn modified(&self) -> io::Result<SystemTime> {
        Ok(at(self.st.modified))
    }

    pub fn accessed(&self) -> io::Result<SystemTime> {
        Ok(at(self.st.accessed))
    }

    pub fn created(&self) -> io::Result<SystemTime> {
        Ok(at(self.st.created))
    }

    pub(crate) fn stat(&self) -> &Stat {
        &self.st
    }
}

impl fmt::Debug for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Metadata")
            .field("file_type", &self.file_type())
            .field("permissions", &self.permissions())
            .field("len", &self.len())
            .field("modified", &at(self.st.modified))
            .field("accessed", &at(self.st.accessed))
            .field("created", &at(self.st.created))
            .finish_non_exhaustive()
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct FileType {
    mode: u32,
}

impl FileType {
    pub fn is_dir(&self) -> bool {
        self.mode == 0o040000
    }

    pub fn is_file(&self) -> bool {
        self.mode == 0o100000
    }

    pub fn is_symlink(&self) -> bool {
        self.mode == 0o120000
    }

    pub(crate) fn raw(&self) -> u32 {
        self.mode
    }
}

impl fmt::Debug for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileType").field("is_file", &self.is_file()).field("is_dir", &self.is_dir()).field("is_symlink", &self.is_symlink()).finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Permissions {
    mode: u32,
}

impl Permissions {
    pub(crate) fn of_mode(mode: u32) -> Permissions {
        Permissions { mode }
    }

    pub(crate) fn bits(&self) -> u32 {
        self.mode
    }

    pub fn readonly(&self) -> bool {
        self.mode & 0o222 == 0
    }

    pub fn set_readonly(&mut self, readonly: bool) {
        if readonly {
            self.mode &= !0o222;
        } else {
            self.mode |= 0o222;
        }
    }
}

#[rb("Rust::Sys.show_mode($1)")]
fn show_mode(mode: u32) -> String;

impl fmt::Debug for Permissions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Permissions(FilePermissions {{ mode: {} }})", show_mode(self.mode))
    }
}

#[derive(Copy, Clone, Default)]
pub struct FileTimes {
    accessed: Option<SystemTime>,
    modified: Option<SystemTime>,
    created: Option<SystemTime>, // only a Mac lets a program say that
}

fn nanos(t: Option<SystemTime>) -> Option<i128> {
    t.map(since_epoch)
}

pub fn set_times<P: AsRef<Path>>(path: P, times: FileTimes) -> io::Result<()> {
    check(utimes(path.as_ref(), true, nanos(times.accessed), nanos(times.modified), nanos(times.created)))
}

pub fn set_times_nofollow<P: AsRef<Path>>(path: P, times: FileTimes) -> io::Result<()> {
    check(utimes(path.as_ref(), false, nanos(times.accessed), nanos(times.modified), nanos(times.created)))
}

impl fmt::Debug for FileTimes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("FileTimes").field(&TimesInside(self)).finish()
    }
}

#[rb("(Rust::OS == \"macos\")")]
pub fn on_macos() -> bool;

struct TimesInside<'a>(&'a FileTimes);

impl fmt::Debug for TimesInside<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut b = f.debug_struct("FileTimes");
        b.field("accessed", &self.0.accessed).field("modified", &self.0.modified);
        if on_macos() {
            b.field("created", &self.0.created);
        }
        b.finish()
    }
}

impl FileTimes {
    pub fn new() -> FileTimes {
        FileTimes::default()
    }

    pub fn set_accessed(self, t: SystemTime) -> FileTimes {
        FileTimes { accessed: Some(t), ..self }
    }

    pub fn set_modified(self, t: SystemTime) -> FileTimes {
        FileTimes { modified: Some(t), ..self }
    }

    pub(crate) fn with_created(self, t: SystemTime) -> FileTimes {
        FileTimes { created: Some(t), ..self }
    }
}

// ---- directories ----

pub struct ReadDir {
    root: PathBuf,
    names: std::vec::IntoIter<OsString>,
}

#[rb("Rust::Sys.children($1)")]
fn children(path: &Path) -> Result<Vec<OsString>, i32>;

impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;
    fn next(&mut self) -> Option<io::Result<DirEntry>> {
        self.names.next().map(|name| Ok(DirEntry { root: self.root.clone(), name }))
    }
}

impl fmt::Debug for ReadDir {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ReadDir({:?})", self.root)
    }
}

pub struct DirEntry {
    root: PathBuf,
    name: OsString,
}

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.root.join(&self.name)
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        symlink_metadata(self.path())
    }

    pub fn file_type(&self) -> io::Result<FileType> {
        self.metadata().map(|m| m.file_type())
    }

    pub fn file_name(&self) -> OsString {
        self.name.clone()
    }
}

impl fmt::Debug for DirEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DirEntry({:?})", self.path())
    }
}

pub struct DirBuilder {
    mode: u32,
    recursive: bool,
}

impl fmt::Debug for DirBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirBuilder").field("inner", &ModeInside(self.mode)).field("recursive", &self.recursive).finish()
    }
}

struct ModeInside(u32);

impl fmt::Debug for ModeInside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirBuilder").field("mode", &Bare(show_mode(self.0))).finish()
    }
}

#[rb("Rust::Sys.mkdir($1, $2)")]
fn mkdir(path: &Path, mode: u32) -> Result<(), i32>;

impl DirBuilder {
    pub fn new() -> DirBuilder {
        DirBuilder { mode: 0o777, recursive: false }
    }

    pub fn recursive(&mut self, recursive: bool) -> &mut Self {
        self.recursive = recursive;
        self
    }

    pub(crate) fn set_unix_mode(&mut self, mode: u32) -> &mut Self {
        self.mode = mode;
        self
    }

    pub fn create<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
        if self.recursive { self.create_all(path.as_ref()) } else { check(mkdir(path.as_ref(), self.mode)) }
    }

    fn create_all(&self, path: &Path) -> io::Result<()> {
        if path == Path::new("") {
            return Ok(());
        }
        match check(mkdir(path, self.mode)) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(_) if path.is_dir() => return Ok(()),
            Err(e) => return Err(e),
        }
        match path.parent() {
            Some(p) => self.create_all(p)?,
            None => return Err(plain_error(ErrorKind::Uncategorized, "failed to create whole tree")),
        }
        match check(mkdir(path, self.mode)) {
            Ok(()) => Ok(()),
            Err(_) if path.is_dir() => Ok(()),
            Err(e) => Err(e),
        }
    }
}

// ---- functions ----

#[rb("Rust::Sys.unlink($1)")]
fn unlink(path: &Path) -> Result<(), i32>;
#[rb("Rust::Sys.rename($1, $2)")]
fn move_file(from: &Path, to: &Path) -> Result<(), i32>;
#[rb("Rust::Sys.copy($1, $2)")]
fn copy_file(from: &Path, to: &Path) -> Result<u64, i32>;
#[rb("Rust::Sys.link($1, $2)")]
fn link(from: &Path, to: &Path) -> Result<(), i32>;
#[rb("Rust::Sys.symlink($1, $2)")]
fn symlink(from: &Path, to: &Path) -> Result<(), i32>;
#[rb("Rust::Sys.readlink($1)")]
fn readlink(path: &Path) -> Result<PathBuf, i32>;
#[rb("Rust::Sys.realpath($1)")]
fn realpath(path: &Path) -> Result<PathBuf, i32>;
#[rb("Rust::Sys.rmdir($1)")]
fn rmdir(path: &Path) -> Result<(), i32>;
#[rb("Rust::Sys.remove_tree($1)")]
fn remove_tree(path: &Path) -> Result<(), i32>;

pub fn remove_file<P: AsRef<Path>>(path: P) -> io::Result<()> {
    check(unlink(path.as_ref()))
}

pub fn metadata<P: AsRef<Path>>(path: P) -> io::Result<Metadata> {
    Ok(Metadata { st: check(stat(path.as_ref(), true))? })
}

pub fn symlink_metadata<P: AsRef<Path>>(path: P) -> io::Result<Metadata> {
    Ok(Metadata { st: check(stat(path.as_ref(), false))? })
}

pub fn rename<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<()> {
    check(move_file(from.as_ref(), to.as_ref()))
}

pub fn copy<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<u64> {
    if !metadata(from.as_ref())?.is_file() {
        return Err(plain_error(ErrorKind::InvalidInput, "the source path is neither a regular file nor a symlink to a regular file"));
    }
    check(copy_file(from.as_ref(), to.as_ref()))
}

pub fn hard_link<P: AsRef<Path>, Q: AsRef<Path>>(original: P, new: Q) -> io::Result<()> {
    check(link(original.as_ref(), new.as_ref()))
}

pub fn soft_link<P: AsRef<Path>, Q: AsRef<Path>>(original: P, new: Q) -> io::Result<()> {
    check(symlink(original.as_ref(), new.as_ref()))
}

pub fn read_link<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    check(readlink(path.as_ref()))
}

pub fn canonicalize<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    check(realpath(path.as_ref()))
}

pub fn create_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    DirBuilder::new().create(path)
}

pub fn create_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> {
    DirBuilder::new().recursive(true).create(path)
}

pub fn remove_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    check(rmdir(path.as_ref()))
}

pub fn remove_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> {
    check(remove_tree(path.as_ref()))
}

pub fn read_dir<P: AsRef<Path>>(path: P) -> io::Result<ReadDir> {
    let path = path.as_ref();
    Ok(ReadDir { root: path.to_path_buf(), names: check(children(path))?.into_iter() })
}

pub fn set_permissions<P: AsRef<Path>>(path: P, perm: Permissions) -> io::Result<()> {
    check(chmod(path.as_ref(), perm.mode))
}

pub fn exists<P: AsRef<Path>>(path: P) -> io::Result<bool> {
    path.as_ref().try_exists()
}

impl Path {
    pub fn metadata(&self) -> io::Result<Metadata> {
        metadata(self)
    }

    pub fn symlink_metadata(&self) -> io::Result<Metadata> {
        symlink_metadata(self)
    }

    pub fn canonicalize(&self) -> io::Result<PathBuf> {
        canonicalize(self)
    }

    pub fn read_link(&self) -> io::Result<PathBuf> {
        read_link(self)
    }

    pub fn read_dir(&self) -> io::Result<ReadDir> {
        read_dir(self)
    }

    pub fn exists(&self) -> bool {
        metadata(self).is_ok()
    }

    pub fn try_exists(&self) -> io::Result<bool> {
        match metadata(self) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    pub fn is_file(&self) -> bool {
        metadata(self).map(|m| m.is_file()).unwrap_or(false)
    }

    pub fn is_dir(&self) -> bool {
        metadata(self).map(|m| m.is_dir()).unwrap_or(false)
    }

    pub fn is_symlink(&self) -> bool {
        symlink_metadata(self).map(|m| m.is_symlink()).unwrap_or(false)
    }
}
