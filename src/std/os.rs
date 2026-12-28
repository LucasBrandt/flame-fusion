// Unix only, like the rest of this directory.
pub mod unix {
    pub mod prelude {
        pub use super::super::fd::{AsFd, AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
        pub use super::ffi::{OsStrExt, OsStringExt};
        pub use super::fs::{DirBuilderExt, DirEntryExt, FileExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt};
        pub use super::process::{CommandExt, ExitStatusExt};
    }

    pub mod io {
        pub use super::super::fd::{AsFd, AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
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
        use std::path::Path;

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
                false
            }

            fn into_raw(self) -> i32 {
                self.raw()
            }
        }

        pub trait CommandExt {
            fn exec(&mut self) -> io::Error;
            fn arg0<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command;
            fn process_group(&mut self, group: i32) -> &mut Command;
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
        }

        pub fn parent_id() -> u32 {
            ppid()
        }

        #[rb("Process.ppid")]
        fn ppid() -> u32;
    }
}

pub mod fd {
    use std::fs::File;
    use std::io::{self, Handle, Stderr, Stdin, Stdout};

    pub type RawFd = i32;

    #[rb("$1.fileno")]
    pub fn number(h: &Handle) -> i32;
    #[rb("Rust::Sys.adopt($1)")]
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

    pub trait AsFd {
        fn as_fd(&self) -> i32;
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

    impl AsRawFd for File {
        fn as_raw_fd(&self) -> i32 {
            number(self.handle())
        }
    }

    impl IntoRawFd for File {
        fn into_raw_fd(self) -> i32 {
            release(self.handle())
        }
    }

    impl FromRawFd for File {
        fn from_raw_fd(fd: i32) -> File {
            File::of_handle(adopt(fd))
        }
    }

    impl AsRawFd for Stdin {
        fn as_raw_fd(&self) -> i32 {
            0
        }
    }

    impl AsRawFd for Stdout {
        fn as_raw_fd(&self) -> i32 {
            1
        }
    }

    impl AsRawFd for Stderr {
        fn as_raw_fd(&self) -> i32 {
            2
        }
    }
}
