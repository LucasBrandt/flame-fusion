use std::collections::BTreeMap;
use std::error;
use std::ffi::{show_c, OsStr, OsString};
use std::fmt;
use std::fs::{on_macos, File};
use std::io::{self, check, close, Handle, Read, Write};
use std::path::{Path, PathBuf};

// ---- this process ----

#[rb("Rust.exit($1)")]
pub fn exit(code: i32) -> !;
#[rb("Rust::Sys.abort")]
pub fn abort() -> !;
#[rb("$$")]
pub fn id() -> u32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ExitCode {
    code: u8,
}

impl ExitCode {
    pub const SUCCESS: ExitCode = ExitCode { code: 0 };
    pub const FAILURE: ExitCode = ExitCode { code: 1 };

    pub fn exit_process(self) -> ! {
        exit(self.code as i32)
    }
}

impl Default for ExitCode {
    fn default() -> ExitCode {
        ExitCode::SUCCESS
    }
}

impl From<u8> for ExitCode {
    fn from(code: u8) -> ExitCode {
        ExitCode { code }
    }
}

impl fmt::Debug for ExitCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ExitCode(unix_exit_status({}))", self.code)
    }
}

pub trait Termination {
    fn report(self) -> ExitCode;
}

impl Termination for () {
    fn report(self) -> ExitCode {
        ExitCode::SUCCESS
    }
}

impl Termination for ExitCode {
    fn report(self) -> ExitCode {
        self
    }
}

impl<T: Termination, E: fmt::Debug> Termination for Result<T, E> {
    fn report(self) -> ExitCode {
        match self {
            Ok(v) => v.report(),
            Err(e) => {
                eprintln!("Error: {:?}", e);
                ExitCode::FAILURE
            }
        }
    }
}

// ---- how a child ended ----

#[derive(PartialEq, Eq, Clone, Copy, Default)]
pub struct ExitStatus {
    raw: i32,
}

#[rb("Rust::Sys.signal_name($1)")]
fn signal_name(signal: i32) -> Option<&'static str>;

impl ExitStatus {
    pub(crate) fn of_raw(raw: i32) -> ExitStatus {
        ExitStatus { raw }
    }

    pub(crate) fn raw(&self) -> i32 {
        self.raw
    }

    pub fn success(&self) -> bool {
        self.raw == 0
    }

    pub fn code(&self) -> Option<i32> {
        if self.raw & 0x7f == 0 { Some((self.raw >> 8) & 0xff) } else { None }
    }

    pub(crate) fn killed_by(&self) -> Option<i32> {
        let n = self.raw & 0x7f;
        if n != 0 && n != 0x7f { Some(n) } else { None }
    }

    pub(crate) fn dumped(&self) -> bool {
        self.killed_by().is_some() && self.raw & 0x80 != 0
    }

    pub(crate) fn stopped_by(&self) -> Option<i32> {
        if on_macos() {
            if self.raw & 0x7f == 0x7f && self.raw >> 8 != 0x13 { Some(self.raw >> 8) } else { None }
        } else if self.raw & 0xff == 0x7f {
            Some((self.raw >> 8) & 0xff)
        } else {
            None
        }
    }

    pub(crate) fn went_on(&self) -> bool {
        if on_macos() { self.raw & 0x7f == 0x7f && self.raw >> 8 == 0x13 } else { self.raw == 0xffff }
    }
}

fn write_signal(f: &mut fmt::Formatter<'_>, signal: i32) -> fmt::Result {
    match signal_name(signal) {
        Some(name) => write!(f, "{} ({})", signal, name),
        None => write!(f, "{}", signal),
    }
}

impl fmt::Display for ExitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(code) = self.code() {
            write!(f, "exit status: {}", code)
        } else if let Some(signal) = self.killed_by() {
            f.write_str("signal: ")?;
            write_signal(f, signal)?;
            if self.dumped() {
                f.write_str(" (core dumped)")?;
            }
            Ok(())
        } else if let Some(signal) = self.stopped_by() {
            f.write_str("stopped (not terminated) by signal: ")?;
            write_signal(f, signal)
        } else if self.went_on() {
            f.write_str("continued (WIFCONTINUED)")
        } else {
            write!(f, "unrecognised wait status: {} {:#x}", self.raw, self.raw)
        }
    }
}

impl fmt::Debug for ExitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ExitStatus").field(&format_args!("unix_wait_status({}, \"{}\")", self.raw, self)).finish()
    }
}

#[derive(PartialEq, Eq, Clone)]
pub struct Output {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

// Bytes that are shown as text if they are any.
struct Shown<'a>(&'a [u8]);

impl fmt::Debug for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match std::str::from_utf8(self.0) {
            Ok(s) => write!(f, "{:?}", s),
            Err(_) => write!(f, "{:?}", self.0),
        }
    }
}

impl fmt::Debug for Output {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Output").field("status", &self.status).field("stdout", &Shown(&self.stdout)).field("stderr", &Shown(&self.stderr)).finish()
    }
}

// ---- pipes ----

pub struct Stdio {
    kind: StdioKind,
}

enum StdioKind {
    Inherit,
    Null,
    Piped,
    Open(Handle),
}

impl Stdio {
    pub fn piped() -> Stdio {
        Stdio { kind: StdioKind::Piped }
    }

    pub fn inherit() -> Stdio {
        Stdio { kind: StdioKind::Inherit }
    }

    pub fn null() -> Stdio {
        Stdio { kind: StdioKind::Null }
    }

    pub(crate) fn of_handle(h: Handle) -> Stdio {
        Stdio { kind: StdioKind::Open(h) }
    }
}

impl fmt::Debug for Stdio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Stdio { .. }")
    }
}

impl From<io::PipeReader> for Stdio {
    fn from(p: io::PipeReader) -> Stdio {
        Stdio::of_handle(io::duplicate(p.handle()).unwrap())
    }
}

impl From<io::PipeWriter> for Stdio {
    fn from(p: io::PipeWriter) -> Stdio {
        Stdio::of_handle(io::duplicate(p.handle()).unwrap())
    }
}

// A Command holds on to what it was given until it is dropped, and the other end can tell.
impl Drop for Stdio {
    fn drop(&mut self) {
        if let StdioKind::Open(h) = &self.kind {
            close(h);
        }
    }
}

impl From<File> for Stdio {
    fn from(file: File) -> Stdio {
        Stdio::of_handle(io::duplicate(file.handle()).unwrap())
    }
}

pub struct ChildStdin {
    handle: Handle,
}

impl ChildStdin {
    pub(crate) fn handle(&self) -> &Handle {
        &self.handle
    }
}

impl Drop for ChildStdin {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

impl fmt::Debug for ChildStdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChildStdin { .. }")
    }
}

impl From<ChildStdin> for Stdio {
    fn from(s: ChildStdin) -> Stdio {
        Stdio::of_handle(io::duplicate(&s.handle).unwrap())
    }
}

impl Write for ChildStdin {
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

impl Write for &ChildStdin {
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

pub struct ChildStdout {
    handle: Handle,
}

impl ChildStdout {
    pub(crate) fn handle(&self) -> &Handle {
        &self.handle
    }
}

impl Drop for ChildStdout {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

impl fmt::Debug for ChildStdout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChildStdout { .. }")
    }
}

impl From<ChildStdout> for Stdio {
    fn from(s: ChildStdout) -> Stdio {
        Stdio::of_handle(io::duplicate(&s.handle).unwrap())
    }
}

impl Read for ChildStdout {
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

pub struct ChildStderr {
    handle: Handle,
}

impl ChildStderr {
    pub(crate) fn handle(&self) -> &Handle {
        &self.handle
    }
}

impl Drop for ChildStderr {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

impl fmt::Debug for ChildStderr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChildStderr { .. }")
    }
}

impl From<ChildStderr> for Stdio {
    fn from(s: ChildStderr) -> Stdio {
        Stdio::of_handle(io::duplicate(&s.handle).unwrap())
    }
}

impl Read for ChildStderr {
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

// ---- Command ----

pub struct Command {
    program: OsString,
    arg0: Option<OsString>,
    args: Vec<OsString>,
    vars: BTreeMap<OsString, Option<OsString>>,
    clear: bool,
    dir: Option<PathBuf>,
    stdin: Option<Stdio>,
    stdout: Option<Stdio>,
    stderr: Option<Stdio>,
    group: Option<i32>,
    uid: Option<u32>,
    gid: Option<u32>,
    before: Vec<Box<dyn FnMut() -> io::Result<()> + Send + Sync>>, // what the new process does before it becomes the program
}

// Everything Process.spawn wants to know. The answer has the parent's ends of the pipes.
#[rb("Rust::Sys.spawn($1, $2, $3, $4, $5)")]
fn spawn(command: (Vec<OsString>, Vec<(OsString, Option<OsString>)>, bool, Option<&Path>), kinds: Vec<&str>, given: Vec<Option<&Handle>>, first: Option<First<'_>>, group: Option<i32>) -> Result<(u32, Option<Handle>, Option<Handle>, Option<Handle>), i32>;
#[rb("Rust::Sys.exec($1, $2, $3, $4)")]
fn exec(command: (Vec<OsString>, Vec<(OsString, Option<OsString>)>, bool, Option<&Path>), kinds: Vec<&str>, given: Vec<Option<&Handle>>, first: First<'_>) -> i32;
#[rb("Rust::Sys.become($1, $2)")]
fn enter(group: Option<i32>, ids: (Option<u32>, Option<u32>)) -> Result<(), i32>;

// Runs in the new process, once its streams and its directory are there. An error, if there is one, is what `spawn` says.
type First<'a> = &'a mut dyn FnMut() -> i32;
#[rb("Rust::Sys.wait($1, $2)")]
fn wait(pid: u32, block: bool) -> Result<Option<i32>, i32>;
#[rb("Rust::Sys.kill($1)")]
fn kill(pid: u32) -> Result<(), i32>;
#[rb("Rust::Sys.read_both($1, $2)")]
fn read_both(a: Option<&Handle>, b: Option<&Handle>) -> Result<(Vec<u8>, Vec<u8>), i32>;

// The parts of a Command, as `{:#?}` has them.
struct Text<'a>(&'a OsStr);

impl fmt::Debug for Text<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        show_c(self.0.as_encoded_bytes(), f)
    }
}

struct Environment<'a>(&'a Command);

impl fmt::Debug for Environment<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandEnv").field("clear", &self.0.clear).field("vars", &self.0.vars).finish()
    }
}

impl fmt::Debug for StdioKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StdioKind::Inherit => f.write_str("Inherit"),
            StdioKind::Null => f.write_str("Null"),
            StdioKind::Piped => f.write_str("MakePipe"),
            StdioKind::Open(h) => f.debug_tuple("Fd").field(&Descriptor(number_of(h))).finish(),
        }
    }
}

#[rb("$1.fileno")]
fn number_of(h: &Handle) -> i32;

struct Descriptor(i32);

impl fmt::Debug for Descriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("FileDesc").field(&Owned(self.0)).finish()
    }
}

struct Owned(i32);

impl fmt::Debug for Owned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedFd").field("fd", &self.0).finish()
    }
}

fn first_of(group: Option<i32>, ids: (Option<u32>, Option<u32>), before: &mut Vec<Box<dyn FnMut() -> io::Result<()> + Send + Sync>>) -> i32 {
    if let Err(code) = enter(group, ids) {
        return code;
    }
    for f in before {
        if let Err(e) = f() {
            return e.raw_os_error().unwrap_or(22);
        }
    }
    0
}

impl Command {
    pub fn new<S: AsRef<OsStr>>(program: S) -> Command {
        Command {
            program: program.as_ref().to_os_string(),
            arg0: None,
            args: Vec::new(),
            vars: BTreeMap::new(),
            clear: false,
            dir: None,
            stdin: None,
            stdout: None,
            stderr: None,
            group: None,
            uid: None,
            gid: None,
            before: Vec::new(),
        }
    }

    pub fn arg<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command {
        self.args.push(arg.as_ref().to_os_string());
        self
    }

    pub fn args<I: IntoIterator<Item = S>, S: AsRef<OsStr>>(&mut self, args: I) -> &mut Command {
        for a in args {
            self.arg(a);
        }
        self
    }

    pub(crate) fn set_arg0(&mut self, arg: &OsStr) -> &mut Command {
        self.arg0 = Some(arg.to_os_string());
        self
    }

    pub fn env<K: AsRef<OsStr>, V: AsRef<OsStr>>(&mut self, key: K, val: V) -> &mut Command {
        self.vars.insert(key.as_ref().to_os_string(), Some(val.as_ref().to_os_string()));
        self
    }

    pub fn envs<I: IntoIterator<Item = (K, V)>, K: AsRef<OsStr>, V: AsRef<OsStr>>(&mut self, vars: I) -> &mut Command {
        for (k, v) in vars {
            self.env(k, v);
        }
        self
    }

    pub fn env_remove<K: AsRef<OsStr>>(&mut self, key: K) -> &mut Command {
        let key = key.as_ref().to_os_string();
        if self.clear {
            self.vars.remove(&key);
        } else {
            self.vars.insert(key, None);
        }
        self
    }

    pub fn env_clear(&mut self) -> &mut Command {
        self.clear = true;
        self.vars.clear();
        self
    }

    pub fn current_dir<P: AsRef<Path>>(&mut self, dir: P) -> &mut Command {
        self.dir = Some(dir.as_ref().to_path_buf());
        self
    }

    pub(crate) fn set_group(&mut self, group: i32) -> &mut Command {
        self.group = Some(group);
        self
    }

    pub(crate) fn set_ids(&mut self, uid: Option<u32>, gid: Option<u32>) -> &mut Command {
        self.uid = uid.or(self.uid);
        self.gid = gid.or(self.gid);
        self
    }

    pub(crate) fn do_before(&mut self, f: Box<dyn FnMut() -> io::Result<()> + Send + Sync>) -> &mut Command {
        self.before.push(f);
        self
    }

    pub fn stdin<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.stdin = Some(cfg.into());
        self
    }

    pub fn stdout<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.stdout = Some(cfg.into());
        self
    }

    pub fn stderr<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command {
        self.stderr = Some(cfg.into());
        self
    }

    // `{:#?}` has the fields of the real one, those that were set.
    fn show(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("Command");
        let args = self.argv();
        d.field("program", &Text(&self.program)).field("args", &args[1..].iter().map(|a| Text(a)).collect::<Vec<_>>());
        if self.clear || !self.vars.is_empty() {
            d.field("env", &Environment(self));
        }
        if let Some(dir) = &self.dir {
            d.field("cwd", &Some(Text(dir.as_os_str())));
        }
        for (name, id) in [("uid", self.uid), ("gid", self.gid)] {
            if id.is_some() {
                d.field(name, &id);
            }
        }
        for (name, stream) in [("stdin", &self.stdin), ("stdout", &self.stdout), ("stderr", &self.stderr)] {
            if let Some(s) = stream {
                d.field(name, &Some(&s.kind));
            }
        }
        if self.group.is_some() {
            d.field("pgroup", &self.group);
        }
        if !std::fs::on_macos() {
            d.field("create_pidfd", &false);
        }
        d.finish()
    }

    fn argv(&self) -> Vec<OsString> {
        let mut out = vec![self.program.clone(), self.arg0.as_ref().unwrap_or(&self.program).clone()];
        out.extend(self.args.iter().cloned());
        out
    }

    fn changes(&self) -> Vec<(OsString, Option<OsString>)> {
        self.vars.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    // How each stream is to be, and what was given for it.
    fn streams<'a>(&'a self, defaults: [&'static str; 3]) -> (Vec<&'static str>, Vec<Option<&'a Handle>>) {
        let mut kinds = Vec::new();
        let mut given = Vec::new();
        for (cfg, default) in [&self.stdin, &self.stdout, &self.stderr].into_iter().zip(defaults) {
            let mut handle = None;
            kinds.push(match cfg {
                None => default,
                Some(s) => match &s.kind {
                    StdioKind::Inherit => "inherit",
                    StdioKind::Null => "null",
                    StdioKind::Piped => "piped",
                    StdioKind::Open(h) => {
                        handle = Some(h);
                        "open"
                    }
                },
            });
            given.push(handle);
        }
        (kinds, given)
    }

    fn start(&mut self, stdin: &'static str, stdout: &'static str, stderr: &'static str) -> io::Result<Child> {
        self.checked()?;
        let mut before = std::mem::take(&mut self.before);
        let plain = before.is_empty() && self.uid.is_none() && self.gid.is_none();
        let (group, ids) = (self.group, (self.uid, self.gid));
        let mut first = || first_of(group, ids, &mut before);
        let (kinds, given) = self.streams([stdin, stdout, stderr]);
        let made = spawn((self.argv(), self.changes(), self.clear, self.dir.as_deref()), kinds, given, if plain { None } else { Some(&mut first) }, group);
        self.before = before;
        let (pid, i, o, e) = check(made)?;
        Ok(Child {
            pid,
            status: None,
            stdin: i.map(|h| ChildStdin { handle: h }),
            stdout: o.map(|h| ChildStdout { handle: h }),
            stderr: e.map(|h| ChildStderr { handle: h }),
        })
    }

    pub fn spawn(&mut self) -> io::Result<Child> {
        self.start("inherit", "inherit", "inherit")
    }

    pub fn output(&mut self) -> io::Result<Output> {
        self.start("null", "piped", "piped")?.wait_with_output()
    }

    pub fn status(&mut self) -> io::Result<ExitStatus> {
        self.start("inherit", "inherit", "inherit")?.wait()
    }

    // What the system could not tell from the end of the text.
    fn checked(&self) -> io::Result<()> {
        let texts = self.argv().into_iter().chain(self.changes().into_iter().flat_map(|(k, v)| [Some(k), v]).flatten());
        if texts.chain(self.dir.iter().map(|d| d.as_os_str().to_os_string())).any(|s| s.as_encoded_bytes().contains(&0)) {
            return Err(io::plain_error(io::ErrorKind::InvalidInput, "nul byte found in provided data"));
        }
        Ok(())
    }

    pub(crate) fn replace_process(&mut self) -> io::Error {
        if let Err(e) = self.checked() {
            return e;
        }
        let mut before = std::mem::take(&mut self.before);
        let (group, ids) = (self.group, (self.uid, self.gid));
        let mut first = || first_of(group, ids, &mut before);
        let (kinds, given) = self.streams(["inherit", "inherit", "inherit"]);
        let code = exec((self.argv(), self.changes(), self.clear, self.dir.as_deref()), kinds, given, &mut first);
        self.before = before;
        io::Error::from_raw_os_error(code)
    }

    pub fn get_program(&self) -> &OsStr {
        &self.program
    }

    pub fn get_args(&self) -> CommandArgs<'_> {
        CommandArgs { inner: self.args.iter() }
    }

    pub fn get_envs(&self) -> CommandEnvs<'_> {
        CommandEnvs { inner: self.changes().into_iter() }
    }

    pub fn get_current_dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            return self.show(f);
        }
        if let Some(dir) = &self.dir {
            write!(f, "cd {:?} && ", dir)?;
        }
        if self.clear {
            f.write_str("env -i ")?;
        } else if self.vars.values().any(|v| v.is_none()) {
            f.write_str("env ")?;
            for (key, value) in &self.vars {
                if value.is_none() {
                    write!(f, "-u {} ", key.to_string_lossy())?;
                }
            }
        }
        for (key, value) in &self.vars {
            if let Some(value) = value {
                write!(f, "{}={:?} ", key.to_string_lossy(), value)?;
            }
        }
        if let Some(arg0) = self.arg0.as_ref().filter(|a| **a != self.program) {
            write!(f, "[{:?}] {:?}", self.program, arg0)?;
        } else {
            write!(f, "{:?}", self.program)?;
        }
        for arg in &self.args {
            write!(f, " {:?}", arg)?;
        }
        Ok(())
    }
}

pub struct CommandArgs<'a> {
    inner: std::slice::Iter<'a, OsString>,
}

impl<'a> Iterator for CommandArgs<'a> {
    type Item = &'a OsStr;
    fn next(&mut self) -> Option<&'a OsStr> {
        self.inner.next().map(|s| s.as_os_str())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

pub struct CommandEnvs<'a> {
    inner: std::vec::IntoIter<(OsString, Option<OsString>)>,
}

impl<'a> Iterator for CommandEnvs<'a> {
    type Item = (&'a OsStr, Option<&'a OsStr>);
    fn next(&mut self) -> Option<(&'a OsStr, Option<&'a OsStr>)> {
        self.inner.next()
    }
}

// ---- Child ----

pub struct Child {
    pid: u32,
    status: Option<ExitStatus>,
    pub stdin: Option<ChildStdin>,
    pub stdout: Option<ChildStdout>,
    pub stderr: Option<ChildStderr>,
}

impl fmt::Debug for Child {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Child").field("stdin", &self.stdin).field("stdout", &self.stdout).field("stderr", &self.stderr).finish_non_exhaustive()
    }
}

impl Child {
    pub fn id(&self) -> u32 {
        self.pid
    }

    pub fn kill(&mut self) -> io::Result<()> {
        if self.status.is_some() { Ok(()) } else { check(kill(self.pid)) }
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        drop(self.stdin.take());
        if self.status.is_none() {
            self.status = check(wait(self.pid, true))?.map(|raw| ExitStatus { raw });
        }
        Ok(self.status.unwrap())
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        if self.status.is_none() {
            self.status = check(wait(self.pid, false))?.map(|raw| ExitStatus { raw });
        }
        Ok(self.status)
    }

    pub fn wait_with_output(self) -> io::Result<Output> {
        let mut me = self;
        drop(me.stdin.take());
        let (stdout, stderr) = check(read_both(me.stdout.as_ref().map(|s| &s.handle), me.stderr.as_ref().map(|s| &s.handle)))?;
        let status = me.wait()?;
        Ok(Output { status, stdout, stderr })
    }
}

