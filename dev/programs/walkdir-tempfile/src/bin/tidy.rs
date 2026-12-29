//! Makes a little tree of files in a temporary directory, and looks through it.
use std::ffi::OsStr;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use tempfile::{tempdir, tempfile, Builder, NamedTempFile};
use walkdir::{DirEntry, WalkDir};

fn hidden(e: &DirEntry) -> bool {
    e.file_name().to_str().is_some_and(|s| s.starts_with('.'))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir_all(root.join("src/deep"))?;
    fs::create_dir(root.join(".git"))?;
    for (name, body) in [("src/main.rs", "fn main() {}\n"), ("src/deep/lib.rs", "// lib\n"), ("README.md", "# hi\n"), (".git/config", "x")] {
        fs::write(root.join(name), body)?;
    }
    for e in WalkDir::new(root).sort_by_file_name().into_iter().filter_entry(|e| !hidden(e) || e.depth() == 0) {
        let e = e?;
        let name = e.path().strip_prefix(root)?;
        println!("{}{} {}", "  ".repeat(e.depth()), name.display(), if e.file_type().is_dir() { "dir".to_string() } else { e.metadata()?.len().to_string() });
    }
    let rust = WalkDir::new(root).min_depth(1).max_depth(3).into_iter().filter_map(Result::ok).filter(|e| e.path().extension() == Some(OsStr::new("rs"))).count();
    println!("{rust} rust files");
    let mut found: Vec<String> = glob::glob(root.join("**/*.rs").to_str().unwrap())?.map(|p| p.unwrap().strip_prefix(root).unwrap().display().to_string()).collect();
    found.sort();
    println!("{found:?}");
    let pat = glob::Pattern::new("[a-m]*.t?t")?;
    println!("{} {} {}", pat.matches("abc.txt"), pat.matches("zed.txt"), glob::Pattern::new("[").unwrap_err());

    let mut f = tempfile()?;
    writeln!(f, "one")?;
    f.write_all(b"two")?;
    f.seek(SeekFrom::Start(2))?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    println!("{s:?}");
    let named = Builder::new().prefix("job-").suffix(".log").tempfile_in(root)?;
    let shown = named.path().file_name().unwrap().to_string_lossy().into_owned();
    println!("{} {} {}", shown.starts_with("job-"), shown.ends_with(".log"), named.path().exists());
    let path = named.path().to_owned();
    drop(named);
    println!("{}", path.exists());
    let kept = NamedTempFile::new_in(root)?;
    kept.persist(root.join("kept.txt"))?;
    println!("{}", root.join("kept.txt").is_file());
    let gone = root.to_owned();
    dir.close()?;
    println!("{} {}", gone.exists(), WalkDir::new("/no/such/dir").into_iter().next().unwrap().unwrap_err());
    Ok(())
}
