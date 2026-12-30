// Unix only, like the rest of this directory.
pub mod unix {
    pub mod prelude {
        pub use super::super::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
        pub use super::ffi::{OsStrExt, OsStringExt};
        pub use super::fs::{DirBuilderExt, DirEntryExt, FileExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt};
        pub use super::process::{CommandExt, ExitStatusExt};
    }

    pub mod io {
        pub use super::super::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
    }

    pub mod ffi {
        use std::ffi::{OsStr, OsString};

        pub trait OsStrExt {
            fn from_bytes(slice: &[u8]) -> &Self;
            fn as_bytes(&self) -> &[u8];
        }

        impl OsStrExt for OsStr {
            fn from_bytes(slice: &[u8]) -> &OsStr {
                OsStr::from_encoded_bytes_unchecked(slice)
            }

            fn as_bytes(&self) -> &[u8] {
                self.as_encoded_bytes()
            }
        }

        pub trait OsStringExt {
            fn from_vec(vec: Vec<u8>) -> Self;
            fn into_vec(self) -> Vec<u8>;
        }

        impl OsStringExt for OsString {
            fn from_vec(vec: Vec<u8>) -> OsString {
                OsString::from_encoded_bytes_unchecked(vec)
            }

            fn into_vec(self) -> Vec<u8> {
                self.into_encoded_bytes()
            }
        }
    }

    pub mod fs {
        use std::fs::{self, DirBuilder, DirEntry, File, FileType, Metadata, OpenOptions, Permissions};
        use std::io;
        use std::os::fd::{AsFd, AsRawFd};
        use std::path::Path;

        #[rb("Rust::Sys.chown($1, $2, $3, $4)")]
        fn own(path: &Path, follow: bool, uid: Option<u32>, gid: Option<u32>) -> Result<(), i32>;
        #[rb("Rust::Sys.fchown($1, $2, $3)")]
        fn own_open(fd: i32, uid: Option<u32>, gid: Option<u32>) -> Result<(), i32>;
        #[rb("Rust::Sys.chroot($1)")]
        fn new_root(path: &Path) -> Result<(), i32>;

        pub fn chown<P: AsRef<Path>>(path: P, uid: Option<u32>, gid: Option<u32>) -> io::Result<()> {
            io::check(own(path.as_ref(), true, uid, gid))
        }

        pub fn lchown<P: AsRef<Path>>(path: P, uid: Option<u32>, gid: Option<u32>) -> io::Result<()> {
            io::check(own(path.as_ref(), false, uid, gid))
        }

        pub fn fchown<F: AsFd>(fd: F, uid: Option<u32>, gid: Option<u32>) -> io::Result<()> {
            io::check(own_open(fd.as_fd().as_raw_fd(), uid, gid))
        }

        pub fn chroot<P: AsRef<Path>>(path: P) -> io::Result<()> {
            io::check(new_root(path.as_ref()))
        }

        pub fn symlink<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
            fs::soft_link(original, link)
        }

        pub trait PermissionsExt {
            fn mode(&self) -> u32;
            fn set_mode(&mut self, mode: u32);
            fn from_mode(mode: u32) -> Self;
        }

        impl PermissionsExt for Permissions {
            fn mode(&self) -> u32 {
                self.bits()
            }

            fn set_mode(&mut self, mode: u32) {
                *self = Permissions::of_mode(mode);
            }

            fn from_mode(mode: u32) -> Permissions {
                Permissions::of_mode(mode)
            }
        }

        pub trait OpenOptionsExt {
            fn mode(&mut self, mode: u32) -> &mut Self;
            fn custom_flags(&mut self, flags: i32) -> &mut Self;
        }

        impl OpenOptionsExt for OpenOptions {
            fn mode(&mut self, mode: u32) -> &mut Self {
                self.set_unix_mode(mode)
            }

            fn custom_flags(&mut self, flags: i32) -> &mut Self {
                self.set_custom_flags(flags)
            }
        }

        pub trait DirBuilderExt {
            fn mode(&mut self, mode: u32) -> &mut Self;
        }

        impl DirBuilderExt for DirBuilder {
            fn mode(&mut self, mode: u32) -> &mut Self {
                self.set_unix_mode(mode)
            }
        }

        pub trait MetadataExt {
            fn dev(&self) -> u64;
            fn ino(&self) -> u64;
            fn mode(&self) -> u32;
            fn nlink(&self) -> u64;
            fn uid(&self) -> u32;
            fn gid(&self) -> u32;
            fn rdev(&self) -> u64;
            fn size(&self) -> u64;
            fn atime(&self) -> i64;
            fn atime_nsec(&self) -> i64;
            fn mtime(&self) -> i64;
            fn mtime_nsec(&self) -> i64;
            fn ctime(&self) -> i64;
            fn ctime_nsec(&self) -> i64;
            fn blksize(&self) -> u64;
            fn blocks(&self) -> u64;
        }

        const NANOS: i128 = 1_000_000_000;

        impl MetadataExt for Metadata {
            fn dev(&self) -> u64 {
                self.stat().dev
            }

            fn ino(&self) -> u64 {
                self.stat().ino
            }

            fn mode(&self) -> u32 {
                self.stat().mode
            }

            fn nlink(&self) -> u64 {
                self.stat().nlink
            }

            fn uid(&self) -> u32 {
                self.stat().uid
            }

            fn gid(&self) -> u32 {
                self.stat().gid
            }

            fn rdev(&self) -> u64 {
                self.stat().rdev
            }

            fn size(&self) -> u64 {
                self.stat().size
            }

            fn atime(&self) -> i64 {
                self.stat().accessed.div_euclid(NANOS) as i64
            }

            fn atime_nsec(&self) -> i64 {
                self.stat().accessed.rem_euclid(NANOS) as i64
            }

            fn mtime(&self) -> i64 {
                self.stat().modified.div_euclid(NANOS) as i64
            }

            fn mtime_nsec(&self) -> i64 {
                self.stat().modified.rem_euclid(NANOS) as i64
            }

            fn ctime(&self) -> i64 {
                self.stat().changed.div_euclid(NANOS) as i64
            }

            fn ctime_nsec(&self) -> i64 {
                self.stat().changed.rem_euclid(NANOS) as i64
            }

            fn blksize(&self) -> u64 {
                self.stat().blksize
            }

            fn blocks(&self) -> u64 {
                self.stat().blocks
            }
        }

        pub trait FileTypeExt {
            fn is_block_device(&self) -> bool;
            fn is_char_device(&self) -> bool;
            fn is_fifo(&self) -> bool;
            fn is_socket(&self) -> bool;
        }

        impl FileTypeExt for FileType {
            fn is_block_device(&self) -> bool {
                self.raw() == 0o060000
            }

            fn is_char_device(&self) -> bool {
                self.raw() == 0o020000
            }

            fn is_fifo(&self) -> bool {
                self.raw() == 0o010000
            }

            fn is_socket(&self) -> bool {
                self.raw() == 0o140000
            }
        }

        pub trait DirEntryExt {
            fn ino(&self) -> u64;
        }

        impl DirEntryExt for DirEntry {
            fn ino(&self) -> u64 {
                self.metadata().map(|m| m.stat().ino).unwrap_or(0)
            }
        }

        pub trait FileExt {
            fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize>;
            fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize>;

            fn read_exact_at(&self, buf: &mut [u8], offset: u64) -> io::Result<()> {
                let mut at = 0;
                while at < buf.len() {
                    match self.read_at(&mut buf[at..], offset + at as u64)? {
                        0 => return Err(io::plain_error(io::ErrorKind::UnexpectedEof, "failed to fill whole buffer")),
                        n => at += n,
                    }
                }
                Ok(())
            }

            fn write_all_at(&self, buf: &[u8], offset: u64) -> io::Result<()> {
                let mut at = 0;
                while at < buf.len() {
                    match self.write_at(&buf[at..], offset + at as u64)? {
                        0 => return Err(io::plain_error(io::ErrorKind::WriteZero, "failed to write whole buffer")),
                        n => at += n,
                    }
                }
                Ok(())
            }
        }

        impl FileExt for File {
            fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
                self.read_from(buf, offset)
            }

            fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
                self.write_to(buf, offset)
            }
        }
    }

    pub mod net {
        use std::fmt;
        use std::io::{self, check, close, Handle, IoSlice, IoSliceMut, Read, Write};
        use std::net::{self, Shutdown};
        use std::os::fd::number;
        use std::path::{Path, PathBuf};
        use std::time::Duration;

        #[rb("Rust::Sys.unix_connect($1)")]
        fn connect(path: &Path) -> std::result::Result<Handle, i32>;
        #[rb("Rust::Sys.unix_listen($1)")]
        fn listen(path: &Path) -> std::result::Result<Handle, i32>;
        #[rb("Rust::Sys.unix_accept($1)")]
        fn accept(h: &Handle) -> std::result::Result<(Handle, Option<PathBuf>), i32>;
        #[rb("Rust::Sys.unix_pair")]
        fn pair() -> std::result::Result<(Handle, Handle), i32>;
        #[rb("Rust::Sys.unix_datagram($1)")]
        fn datagram(path: &Path) -> std::result::Result<Handle, i32>;
        #[rb("Rust::Sys.unix_loose")]
        fn loose() -> std::result::Result<Handle, i32>;
        #[rb("Rust::Sys.unix_pair(:DGRAM)")]
        fn datagrams() -> std::result::Result<(Handle, Handle), i32>;
        #[rb("Rust::Sys.unix_meet($1, $2)")]
        fn meet(h: &Handle, path: &Path) -> std::result::Result<(), i32>;
        #[rb("Rust::Sys.unix_receive($1, $2)")]
        fn receive(h: &Handle, n: usize) -> std::result::Result<(Vec<u8>, Option<PathBuf>), i32>;
        #[rb("Rust::Sys.unix_send($1, $2, $3)")]
        fn send_to(h: &Handle, bytes: &[u8], path: &Path) -> std::result::Result<usize, i32>;
        #[rb("Rust::Sys.unix_name($1, $2)")]
        fn name(h: &Handle, peer: bool) -> std::result::Result<Option<PathBuf>, i32>;

        fn short(path: &Path) -> io::Result<&Path> {
            if path.as_os_str().as_encoded_bytes().contains(&0) {
                return Err(io::plain_error(io::ErrorKind::InvalidInput, "paths must not contain interior null bytes"));
            }
            let limit = if std::fs::on_macos() { 104 } else { 108 };
            if path.as_os_str().len() < limit { Ok(path) } else { Err(io::plain_error(io::ErrorKind::InvalidInput, "path must be shorter than SUN_LEN")) }
        }

        #[derive(Clone)]
        pub struct SocketAddr {
            path: Option<PathBuf>,
        }

        impl SocketAddr {
            pub fn from_pathname<P: AsRef<Path>>(path: P) -> io::Result<SocketAddr> {
                let path = short(path.as_ref())?;
                Ok(SocketAddr { path: if path.as_os_str().is_empty() { None } else { Some(path.to_path_buf()) } })
            }

            // What to call it for those who take a path.
            fn place(&self) -> &Path {
                self.path.as_deref().unwrap_or(Path::new(""))
            }

            pub fn is_unnamed(&self) -> bool {
                self.path.is_none()
            }

            pub fn as_pathname(&self) -> Option<&Path> {
                self.path.as_deref()
            }
        }

        impl fmt::Debug for SocketAddr {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match &self.path {
                    Some(p) => write!(f, "{:?} (pathname)", p),
                    None => f.write_str("(unnamed)"),
                }
            }
        }

        pub struct UnixStream {
            handle: Handle,
        }

        impl UnixStream {
            pub fn connect<P: AsRef<Path>>(path: P) -> io::Result<UnixStream> {
                Ok(UnixStream { handle: check(connect(short(path.as_ref())?))? })
            }

            pub fn connect_addr(addr: &SocketAddr) -> io::Result<UnixStream> {
                UnixStream::connect(addr.place())
            }

            pub fn pair() -> io::Result<(UnixStream, UnixStream)> {
                let (a, b) = check(pair())?;
                Ok((UnixStream { handle: a }, UnixStream { handle: b }))
            }

            pub fn try_clone(&self) -> io::Result<UnixStream> {
                Ok(UnixStream { handle: check(io::duplicate(&self.handle))? })
            }

            pub fn local_addr(&self) -> io::Result<SocketAddr> {
                Ok(SocketAddr { path: check(name(&self.handle, false))? })
            }

            pub fn peer_addr(&self) -> io::Result<SocketAddr> {
                Ok(SocketAddr { path: check(name(&self.handle, true))? })
            }

            pub fn set_read_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
                net::limit(&self.handle, "read", dur)
            }

            pub fn set_write_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
                net::limit(&self.handle, "write", dur)
            }

            pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
                Ok(net::limit_of(&self.handle, "read"))
            }

            pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
                Ok(net::limit_of(&self.handle, "write"))
            }

            pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
                check(net::nonblocking(&self.handle, on))
            }

            pub fn take_error(&self) -> io::Result<Option<io::Error>> {
                net::error_of(&self.handle)
            }

            pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
                net::shut(&self.handle, how)
            }
        }

        impl Drop for UnixStream {
            fn drop(&mut self) {
                close(&self.handle);
            }
        }

        impl fmt::Debug for UnixStream {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let mut d = f.debug_struct("UnixStream");
                d.field("fd", &number(&self.handle));
                if let Ok(a) = self.local_addr() {
                    d.field("local", &a);
                }
                if let Ok(a) = self.peer_addr() {
                    d.field("peer", &a);
                }
                d.finish()
            }
        }

        impl Read for UnixStream {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                io::read_into(&self.handle, buf)
            }

            fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
                io::read_each(self, bufs)
            }

            fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
                io::read_rest(&self.handle, buf)
            }
        }

        impl Write for UnixStream {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                io::write_from(&self.handle, buf)
            }

            fn is_write_vectored(&self) -> bool {
                true
            }

            fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
                io::write_each(self, bufs)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        impl Read for &UnixStream {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                io::read_into(&self.handle, buf)
            }

            fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
                io::read_each(self, bufs)
            }

            fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
                io::read_rest(&self.handle, buf)
            }
        }

        impl Write for &UnixStream {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                io::write_from(&self.handle, buf)
            }

            fn is_write_vectored(&self) -> bool {
                true
            }

            fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
                io::write_each(self, bufs)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        pub struct UnixDatagram {
            handle: Handle,
        }

        impl UnixDatagram {
            pub fn bind<P: AsRef<Path>>(path: P) -> io::Result<UnixDatagram> {
                Ok(UnixDatagram { handle: check(datagram(short(path.as_ref())?))? })
            }

            pub fn bind_addr(addr: &SocketAddr) -> io::Result<UnixDatagram> {
                UnixDatagram::bind(addr.place())
            }

            pub fn connect_addr(&self, addr: &SocketAddr) -> io::Result<()> {
                self.connect(addr.place())
            }

            pub fn send_to_addr(&self, buf: &[u8], addr: &SocketAddr) -> io::Result<usize> {
                self.send_to(buf, addr.place())
            }

            pub fn unbound() -> io::Result<UnixDatagram> {
                Ok(UnixDatagram { handle: check(loose())? })
            }

            pub fn pair() -> io::Result<(UnixDatagram, UnixDatagram)> {
                let (a, b) = check(datagrams())?;
                Ok((UnixDatagram { handle: a }, UnixDatagram { handle: b }))
            }

            pub fn connect<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
                check(meet(&self.handle, short(path.as_ref())?))
            }

            pub fn try_clone(&self) -> io::Result<UnixDatagram> {
                Ok(UnixDatagram { handle: check(io::duplicate(&self.handle))? })
            }

            pub fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
                let (bytes, path) = check(receive(&self.handle, buf.len()))?;
                buf[..bytes.len()].copy_from_slice(&bytes);
                Ok((bytes.len(), SocketAddr { path }))
            }

            pub fn recv(&self, buf: &mut [u8]) -> io::Result<usize> {
                self.recv_from(buf).map(|r| r.0)
            }

            pub fn send_to<P: AsRef<Path>>(&self, buf: &[u8], path: P) -> io::Result<usize> {
                check(send_to(&self.handle, buf, short(path.as_ref())?))
            }

            pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
                io::write_from(&self.handle, buf)
            }

            pub fn local_addr(&self) -> io::Result<SocketAddr> {
                Ok(SocketAddr { path: check(name(&self.handle, false))? })
            }

            pub fn peer_addr(&self) -> io::Result<SocketAddr> {
                Ok(SocketAddr { path: check(name(&self.handle, true))? })
            }

            pub fn set_read_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
                net::limit(&self.handle, "read", dur)
            }

            pub fn set_write_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
                net::limit(&self.handle, "write", dur)
            }

            pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
                Ok(net::limit_of(&self.handle, "read"))
            }

            pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
                Ok(net::limit_of(&self.handle, "write"))
            }

            pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
                check(net::nonblocking(&self.handle, on))
            }

            pub fn take_error(&self) -> io::Result<Option<io::Error>> {
                net::error_of(&self.handle)
            }

            pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
                net::shut(&self.handle, how)
            }
        }

        impl Drop for UnixDatagram {
            fn drop(&mut self) {
                close(&self.handle);
            }
        }

        impl fmt::Debug for UnixDatagram {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let mut d = f.debug_struct("UnixDatagram");
                d.field("fd", &number(&self.handle));
                if let Ok(a) = self.local_addr() {
                    d.field("local", &a);
                }
                if let Ok(a) = self.peer_addr() {
                    d.field("peer", &a);
                }
                d.finish()
            }
        }

        pub struct UnixListener {
            handle: Handle,
        }

        impl UnixListener {
            pub fn bind<P: AsRef<Path>>(path: P) -> io::Result<UnixListener> {
                Ok(UnixListener { handle: check(listen(short(path.as_ref())?))? })
            }

            pub fn bind_addr(addr: &SocketAddr) -> io::Result<UnixListener> {
                UnixListener::bind(addr.place())
            }

            pub fn accept(&self) -> io::Result<(UnixStream, SocketAddr)> {
                let (handle, path) = check(accept(&self.handle))?;
                Ok((UnixStream { handle }, SocketAddr { path }))
            }

            pub fn incoming(&self) -> Incoming<'_> {
                Incoming { listener: self }
            }

            pub fn try_clone(&self) -> io::Result<UnixListener> {
                Ok(UnixListener { handle: check(io::duplicate(&self.handle))? })
            }

            pub fn local_addr(&self) -> io::Result<SocketAddr> {
                Ok(SocketAddr { path: check(name(&self.handle, false))? })
            }

            pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
                check(net::nonblocking(&self.handle, on))
            }

            pub fn take_error(&self) -> io::Result<Option<io::Error>> {
                net::error_of(&self.handle)
            }
        }

        impl Drop for UnixListener {
            fn drop(&mut self) {
                close(&self.handle);
            }
        }

        impl fmt::Debug for UnixListener {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let mut d = f.debug_struct("UnixListener");
                d.field("fd", &number(&self.handle));
                if let Ok(a) = self.local_addr() {
                    d.field("local", &a);
                }
                d.finish()
            }
        }

        #[derive(Debug)]
        pub struct Incoming<'a> {
            listener: &'a UnixListener,
        }

        impl<'a> Iterator for Incoming<'a> {
            type Item = io::Result<UnixStream>;
            fn next(&mut self) -> Option<io::Result<UnixStream>> {
                Some(self.listener.accept().map(|x| x.0))
            }

            fn size_hint(&self) -> (usize, Option<usize>) {
                (usize::MAX, None)
            }
        }
    }

    pub mod process {
        use std::ffi::OsStr;
        use std::io;
        use std::process::{Command, ExitStatus};

        pub trait ExitStatusExt {
            fn from_raw(raw: i32) -> Self;
            fn signal(&self) -> Option<i32>;
            fn core_dumped(&self) -> bool;
            fn stopped_signal(&self) -> Option<i32>;
            fn continued(&self) -> bool;
            fn into_raw(self) -> i32;
        }

        impl ExitStatusExt for ExitStatus {
            fn from_raw(raw: i32) -> ExitStatus {
                ExitStatus::of_raw(raw)
            }

            fn signal(&self) -> Option<i32> {
                self.killed_by()
            }

            fn core_dumped(&self) -> bool {
                self.dumped()
            }

            fn stopped_signal(&self) -> Option<i32> {
                self.stopped_by()
            }

            fn continued(&self) -> bool {
                self.went_on()
            }

            fn into_raw(self) -> i32 {
                self.raw()
            }
        }

        pub trait CommandExt {
            fn exec(&mut self) -> io::Error;
            fn arg0<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command;
            fn process_group(&mut self, group: i32) -> &mut Command;
            fn uid(&mut self, id: u32) -> &mut Command;
            fn gid(&mut self, id: u32) -> &mut Command;
            fn pre_exec<F: FnMut() -> io::Result<()> + Send + Sync + 'static>(&mut self, f: F) -> &mut Command;

            fn before_exec<F: FnMut() -> io::Result<()> + Send + Sync + 'static>(&mut self, f: F) -> &mut Command {
                self.pre_exec(f)
            }
        }

        impl CommandExt for Command {
            fn exec(&mut self) -> io::Error {
                self.replace_process()
            }

            fn arg0<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command {
                self.set_arg0(arg.as_ref())
            }

            fn process_group(&mut self, group: i32) -> &mut Command {
                self.set_group(group)
            }

            fn uid(&mut self, id: u32) -> &mut Command {
                self.set_ids(Some(id), None)
            }

            fn gid(&mut self, id: u32) -> &mut Command {
                self.set_ids(None, Some(id))
            }

            fn pre_exec<F: FnMut() -> io::Result<()> + Send + Sync + 'static>(&mut self, f: F) -> &mut Command {
                self.do_before(Box::new(f))
            }
        }

        pub fn parent_id() -> u32 {
            ppid()
        }

        #[rb("Process.ppid")]
        fn ppid() -> u32;
    }
}

pub mod darwin {
    pub mod fs {
        use std::fs::{FileTimes, Metadata};
        use std::os::unix::fs::MetadataExt as Unix;
        use std::time::SystemTime;

        pub trait FileTimesExt {
            fn set_created(self, t: SystemTime) -> Self;
        }

        impl FileTimesExt for FileTimes {
            fn set_created(self, t: SystemTime) -> FileTimes {
                self.with_created(t)
            }
        }

        // (Without the flags and the generation, which Ruby does not tell.)
        macro_rules! stat {
            ($($name:ident $of:ident $t:ty;)*) => {
                pub trait MetadataExt {
                    $( fn $name(&self) -> $t; )*
                    fn st_birthtime(&self) -> i64;
                    fn st_birthtime_nsec(&self) -> i64;
                }

                impl MetadataExt for Metadata {
                    $( fn $name(&self) -> $t {
                        Unix::$of(self)
                    } )*

                    fn st_birthtime(&self) -> i64 {
                        self.stat().created.div_euclid(1_000_000_000) as i64
                    }

                    fn st_birthtime_nsec(&self) -> i64 {
                        self.stat().created.rem_euclid(1_000_000_000) as i64
                    }
                }
            };
        }
        stat! {
            st_dev dev u64; st_ino ino u64; st_mode mode u32; st_nlink nlink u64; st_uid uid u32; st_gid gid u32; st_rdev rdev u64; st_size size u64;
            st_atime atime i64; st_atime_nsec atime_nsec i64; st_mtime mtime i64; st_mtime_nsec mtime_nsec i64; st_ctime ctime i64; st_ctime_nsec ctime_nsec i64;
            st_blksize blksize u64; st_blocks blocks u64;
        }
    }
}

pub mod macos {
    pub mod fs {
        pub use super::super::darwin::fs::{FileTimesExt, MetadataExt};
    }
}

pub mod fd {
    use std::fmt;
    use std::fs::File;
    use std::io::{self, Handle, PipeReader, PipeWriter, Stderr, StderrLock, Stdin, StdinLock, Stdout, StdoutLock};
    use std::marker::PhantomData;
    use std::net::{TcpListener, TcpStream, UdpSocket};
    use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
    use std::process::{ChildStderr, ChildStdin, ChildStdout, Stdio};

    pub type RawFd = i32;

    #[rb("Rust::Sys.number($1)")]
    pub fn number(h: &Handle) -> i32;
    #[rb("Rust::Sys.adopt($1, $O)")]
    pub fn adopt(fd: i32) -> Handle;
    #[rb("Rust::Sys.release($1)")]
    pub fn release(h: &Handle) -> i32;

    pub struct OwnedFd {
        handle: Handle,
    }

    impl Drop for OwnedFd {
        fn drop(&mut self) {
            io::close(&self.handle);
        }
    }

    pub trait AsRawFd {
        fn as_raw_fd(&self) -> i32;
    }

    // One that somebody else closes.
    #[derive(Clone, Copy)]
    #[repr(transparent)]
    pub struct BorrowedFd<'fd> {
        fd: i32,
        of: PhantomData<&'fd OwnedFd>,
    }

    impl<'fd> BorrowedFd<'fd> {
        pub const unsafe fn borrow_raw(fd: i32) -> BorrowedFd<'fd> {
            assert!(fd != -1);
            BorrowedFd { fd, of: PhantomData }
        }

        pub fn try_clone_to_owned(&self) -> io::Result<OwnedFd> {
            let handle = adopt(self.fd);
            let copy = io::check(io::duplicate(&handle));
            release(&handle);
            Ok(OwnedFd { handle: copy? })
        }
    }

    impl fmt::Debug for BorrowedFd<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("BorrowedFd").field("fd", &self.fd).finish()
        }
    }

    impl fmt::Debug for OwnedFd {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("OwnedFd").field("fd", &number(&self.handle)).finish()
        }
    }

    impl OwnedFd {
        pub fn try_clone(&self) -> io::Result<OwnedFd> {
            self.as_fd().try_clone_to_owned()
        }
    }

    pub trait AsFd {
        fn as_fd(&self) -> BorrowedFd<'_>;
    }

    impl<T: AsFd + ?Sized> AsFd for &T {
        fn as_fd(&self) -> BorrowedFd<'_> {
            T::as_fd(self)
        }
    }

    impl<T: AsFd + ?Sized> AsFd for &mut T {
        fn as_fd(&self) -> BorrowedFd<'_> {
            T::as_fd(self)
        }
    }

    // What a pointer leads to has the number.
    macro_rules! leads {
        ($($p:ident)*) => { $(
            impl<T: AsRawFd> AsRawFd for $p<T> {
                fn as_raw_fd(&self) -> i32 {
                    T::as_raw_fd(self)
                }
            }

            impl<T: AsFd + ?Sized> AsFd for $p<T> {
                fn as_fd(&self) -> BorrowedFd<'_> {
                    T::as_fd(self)
                }
            }
        )* };
    }
    leads! { Box Rc Arc }

    // Something that has a number, and goes on having it.
    macro_rules! lends {
        ($($t:ty)*) => { $(
            impl AsFd for $t {
                fn as_fd(&self) -> BorrowedFd<'_> {
                    BorrowedFd { fd: self.as_raw_fd(), of: PhantomData }
                }
            }
        )* };
    }
    lends! { BorrowedFd<'_> OwnedFd Stdin Stdout Stderr StdinLock<'_> StdoutLock<'_> StderrLock<'_> }

    // Something that is open until it is dropped, or gives that away.
    macro_rules! owns {
        ($($t:ident)*) => { $(
            lends! { $t }

            impl AsRawFd for $t {
                fn as_raw_fd(&self) -> i32 {
                    number(&self.handle)
                }
            }

            impl IntoRawFd for $t {
                fn into_raw_fd(self) -> i32 {
                    let fd = release(&self.handle);
                    std::mem::forget(self);
                    fd
                }
            }

            impl From<$t> for OwnedFd {
                fn from(x: $t) -> OwnedFd {
                    OwnedFd { handle: adopt(x.into_raw_fd()) }
                }
            }

            impl From<OwnedFd> for $t {
                fn from(fd: OwnedFd) -> $t {
                    $t { handle: adopt(fd.into_raw_fd()) }
                }
            }
        )* };
    }
    owns! { File TcpStream TcpListener UdpSocket UnixStream UnixListener UnixDatagram PipeReader PipeWriter ChildStdin ChildStdout ChildStderr }

    macro_rules! made {
        ($($t:ident)*) => { $(
            impl FromRawFd for $t {
                fn from_raw_fd(fd: i32) -> $t {
                    $t { handle: adopt(fd) }
                }
            }
        )* };
    }
    made! { File TcpStream TcpListener UdpSocket UnixStream UnixListener UnixDatagram PipeReader PipeWriter }

    impl FromRawFd for Stdio {
        fn from_raw_fd(fd: i32) -> Stdio {
            Stdio::of_handle(adopt(fd))
        }
    }

    impl From<OwnedFd> for Stdio {
        fn from(fd: OwnedFd) -> Stdio {
            Stdio::from_raw_fd(fd.into_raw_fd())
        }
    }

    impl AsRawFd for BorrowedFd<'_> {
        fn as_raw_fd(&self) -> i32 {
            self.fd
        }
    }

    impl FromRawFd for OwnedFd {
        fn from_raw_fd(fd: i32) -> OwnedFd {
            assert!(fd != -1);
            OwnedFd { handle: adopt(fd) }
        }
    }

    impl IntoRawFd for OwnedFd {
        fn into_raw_fd(self) -> i32 {
            let fd = release(&self.handle);
            std::mem::forget(self);
            fd
        }
    }

    pub trait IntoRawFd {
        fn into_raw_fd(self) -> i32;
    }

    pub trait FromRawFd {
        fn from_raw_fd(fd: i32) -> Self;
    }

    impl AsRawFd for i32 {
        fn as_raw_fd(&self) -> i32 {
            *self
        }
    }

    impl AsRawFd for OwnedFd {
        fn as_raw_fd(&self) -> i32 {
            number(&self.handle)
        }
    }

    macro_rules! standard {
        ($($t:ty, $n:literal;)*) => { $(
            impl AsRawFd for $t {
                fn as_raw_fd(&self) -> i32 {
                    $n
                }
            }
        )* };
    }
    standard! { Stdin, 0; Stdout, 1; Stderr, 2; StdinLock<'_>, 0; StdoutLock<'_>, 1; StderrLock<'_>, 2; }

    impl IntoRawFd for i32 {
        fn into_raw_fd(self) -> i32 {
            self
        }
    }

    impl FromRawFd for i32 {
        fn from_raw_fd(fd: i32) -> i32 {
            fd
        }
    }
}
