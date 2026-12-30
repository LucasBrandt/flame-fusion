// exit: 1
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, IoSlice, IoSliceMut, Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{DirBuilderExt, DirEntryExt, FileExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

fn e<T: std::fmt::Debug>(r: io::Result<T>) -> String {
    match r { Ok(x) => format!("ok {x:?}"), Err(e) => format!("{:?} {:?} {e}", e.kind(), e.raw_os_error()) }
}

fn main() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("fa-{}", std::process::id()));
    println!("{}", e(DirBuilder::new().mode(0o750).create(&dir)));
    println!("{:o}", fs::metadata(&dir)?.mode());
    println!("{}", e(fs::create_dir(&dir)));
    println!("{}", e(fs::create_dir(dir.join("a/b/c"))));
    println!("{}", e(fs::create_dir_all(dir.join("a/b/c"))));
    println!("{}", e(fs::create_dir_all(dir.join("a/b/c"))));
    fs::write(dir.join("file"), "x")?;
    println!("{}", e(fs::create_dir_all(dir.join("file"))));
    println!("{}", e(fs::create_dir_all(dir.join("file/below"))));
    println!("{}", e(fs::create_dir_all("")));
    println!("{}", e(DirBuilder::new().recursive(true).create(dir.join("q/r"))));

    // Options in every combination that is refused or odd.
    let p = dir.join("opt");
    for bits in 0..64u32 {
        let mut o = OpenOptions::new();
        o.read(bits & 1 != 0).write(bits & 2 != 0).append(bits & 4 != 0).truncate(bits & 8 != 0).create(bits & 16 != 0).create_new(bits & 32 != 0);
        let _ = fs::remove_file(&p);
        if bits % 3 == 0 { fs::write(&p, "old")?; }
        let r = o.open(&p);
        let mut line = format!("{bits:06b} ");
        match r {
            Ok(mut f) => {
                line += &format!("w {:?} ", f.write(b"new!").map_err(|e| e.raw_os_error()));
                line += &format!("p {:?} ", f.stream_position()?);
                f.rewind()?;
                let mut s = String::new();
                line += &format!("r {:?} {s:?} ", f.read_to_string(&mut s).map_err(|e| e.raw_os_error()));
                line += &s;
            }
            Err(x) => line += &format!("{:?} {x}", x.kind()),
        }
        println!("{line} {:?}", fs::read_to_string(&p).ok());
    }

    // Positions.
    let mut f = OpenOptions::new().read(true).write(true).create(true).truncate(true).mode(0o604).open(&p)?;
    println!("{:o}", f.metadata()?.permissions().mode());
    println!("{}", e(f.write_vectored(&[IoSlice::new(b"0123"), IoSlice::new(b""), IoSlice::new(b"456789")])));
    println!("{} {}", e(f.seek(SeekFrom::Current(-3))), e(f.seek(SeekFrom::Current(-30))));
    println!("{} {}", e(f.seek(SeekFrom::End(5))), e(f.write(b"Z")));
    println!("{} {}", e(f.seek_relative(-6)), e(f.stream_position()));
    let (mut a, mut b) = ([0; 2], [0; 9]);
    println!("{} {a:?} {b:?}", e(f.read_vectored(&mut [IoSliceMut::new(&mut a), IoSliceMut::new(&mut b)])));
    println!("{} {}", e(f.write_at(b"ab", 2)), e(f.read_at(&mut a, 15)));
    println!("{} {}", e(f.read_exact_at(&mut b, 10)), e(f.write_all_at(b"end", 20)));
    println!("{} {}", e(f.set_len(4)), e(f.stream_position()));
    println!("{:?} {}", fs::read(&p)?, e(f.read(&mut b)));
    println!("{} {:?}", e(f.set_len(6)), fs::read(&p)?);
    let mut g = f.try_clone()?;
    g.seek(SeekFrom::Start(1))?;
    println!("{}", e(f.stream_position()));
    println!("{}", e(File::open(&dir).and_then(|mut d| d.read(&mut b))));
    println!("{}", e(File::create(&dir).map(|_| ())));
    println!("{} {}", e(File::create_new(&p).map(|_| ())), e(fs::exists(dir.join("no"))));

    // Links and what there is to know of them.
    std::os::unix::fs::symlink("opt", dir.join("link"))?;
    std::os::unix::fs::symlink("nowhere", dir.join("dangling"))?;
    std::os::unix::fs::symlink("loop", dir.join("loop"))?;
    fs::hard_link(&p, dir.join("hard"))?;
    println!("{} {}", fs::metadata(&p)?.nlink(), fs::metadata(&p)?.ino() == fs::symlink_metadata(dir.join("hard"))?.ino());
    for n in ["link", "dangling", "loop", "hard", "a", "opt"] {
        let p = dir.join(n);
        let m = fs::symlink_metadata(&p)?;
        let t = m.file_type();
        println!("{n} {} {} {} {} | {} {} {} {} | {} {} {}", t.is_dir(), t.is_file(), t.is_symlink(), t.is_fifo(), p.exists(), p.is_file(), p.is_dir(), p.is_symlink(), e(p.try_exists()), e(fs::metadata(&p).map(|m| m.len())), e(fs::read_link(&p)));
    }
    println!("{}", e(fs::canonicalize(dir.join("a/../link")).map(|p| p.file_name().map(|x| x.to_owned()))));
    println!("{} {}", e(fs::canonicalize(dir.join("loop"))), e(fs::canonicalize(dir.join("dangling"))));
    println!("{} {}", e(fs::remove_dir(dir.join("a"))), e(fs::remove_dir(&p)));
    println!("{} {}", e(fs::remove_file(dir.join("a")).map_err(|e| io::Error::from(e.kind()))), e(fs::remove_file(dir.join("no"))));
    println!("{} {}", e(fs::remove_dir_all(dir.join("no"))), e(fs::remove_dir_all(dir.join("link"))));
    println!("{} {}", e(fs::rename(dir.join("no"), dir.join("x"))), e(fs::rename(&p, dir.join("a"))));
    println!("{} {}", e(fs::rename(dir.join("a/b"), dir.join("moved"))), dir.join("moved/c").is_dir());

    // Permissions.
    let mut perm = fs::metadata(&p)?.permissions();
    println!("{} {:?}", perm.readonly(), perm);
    perm.set_readonly(true);
    fs::set_permissions(&p, perm.clone())?;
    println!("{:o} {}", fs::metadata(&p)?.mode(), e(OpenOptions::new().append(true).open(&p).map(|_| ())));
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(false);
    println!("{:o} {}", perm.mode(), perm == Permissions::from_mode(perm.mode()));
    fs::set_permissions(&p, Permissions::from_mode(0o4711))?;
    println!("{:o}", fs::metadata(&p)?.permissions().mode());

    // Copies.
    println!("{} {:o}", e(fs::copy(&p, dir.join("copy"))), fs::metadata(dir.join("copy"))?.permissions().mode());
    println!("{}", e(fs::copy(&dir, dir.join("copy"))));
    fs::write(dir.join("there"), "a longer one")?;
    println!("{} {:o}", e(fs::copy(&p, dir.join("there"))), fs::metadata(dir.join("there"))?.permissions().mode());
    println!("{} {}", e(fs::copy(dir.join("no"), dir.join("copy2"))), dir.join("copy2").exists());
    println!("{}", e(io::copy(&mut File::open(&p)?, &mut File::create(dir.join("copy3"))?)));

    // Directories, with names that are no text.
    let _ = File::create(dir.join(OsStr::from_bytes(b"caf\xc3\xa9")));
    let mut all: BTreeMap<OsString, (bool, bool)> = BTreeMap::new();
    for x in fs::read_dir(&dir)? {
        let x = x?;
        assert_eq!(x.path(), dir.join(x.file_name()));
        assert_eq!(x.ino(), fs::symlink_metadata(x.path())?.ino());
        all.insert(x.file_name(), (x.file_type()?.is_dir(), x.metadata()?.is_file()));
    }
    println!("{all:?}");
    println!("{} {}", e(fs::read_dir(&p).map(|_| ())), e(fs::read_dir(dir.join("no")).map(|_| ())));
    let mut d = fs::read_dir(dir.join("moved"))?;
    println!("{:?} {:?}", d.next().map(|x| x.map(|x| format!("{:?}", x).ends_with("moved/c\")"))), d.next().is_none());

    // Buffers around files.
    let mut w = BufWriter::with_capacity(4, File::create(&p)?);
    w.write_all(b"one\ntwo\r\n")?;
    println!("{:?} {:?}", w.buffer(), fs::read(&p)?);
    w.write_all(b"\nlast")?;
    w.seek(SeekFrom::Start(0))?;
    w.write_all(b"O")?;
    println!("{:?}", w.into_inner().map(|f| f.metadata().unwrap().len()).unwrap());
    let mut r = BufReader::new(File::open(&p)?);
    let mut s = String::new();
    println!("{} {s:?}", e(r.read_line(&mut s)));
    println!("{} {}", e(r.stream_position()), e(r.seek_relative(1)));
    println!("{:?}", r.lines().map(|l| l.unwrap()).collect::<Vec<_>>());
    fs::write(&p, b"ok\nb\xffd\nmore")?;
    println!("{:?}", BufReader::new(File::open(&p)?).lines().map(|l| l.map_err(|e| (e.kind(), e.to_string()))).collect::<Vec<_>>());
    println!("{}", e(fs::read_to_string(&p)));
    println!("{:?}", OsString::from_vec(vec![b'a', 0xff, b'\n']));
    println!("{:?} {:?}", Path::new(OsStr::from_bytes(b"/x\xfe/y")), PathBuf::from("a").join("/b").join("../c").components().collect::<Vec<_>>());
    println!("{}", e(File::open("a\0b").map(|_| ())));
    fs::remove_dir_all(&dir)?;
    println!("{}", dir.exists());
    Err(io::Error::new(ErrorKind::Other, "the end"))
}
