// A program that starts itself, a copy of itself, and itself under another name.
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        let name = if args[0].contains('/') { "a path" } else { &args[0] };
        println!("{} in {:?} as {}", args[1], env::current_dir().unwrap().file_name().unwrap(), name);
        println!("{}", env::vars().any(|(k, _)| k.contains("ARG0")));
        return;
    }
    let me = env::current_exe().unwrap();
    let dir = env::temp_dir().join(format!("starts-itself-{}", std::process::id()));
    fs::create_dir_all(dir.join("one")).unwrap();
    fs::create_dir_all(dir.join("two")).unwrap();
    fs::copy(&me, dir.join("one/copy")).unwrap();
    let show = |c: &mut Command| println!("{}", String::from_utf8_lossy(&c.output().unwrap().stdout));
    show(Command::new(&me).arg("self").current_dir(&dir.join("two")));
    show(Command::new("../one/copy").arg("copy").current_dir(&dir.join("two")));
    show(Command::new(&me).arg("other").arg0("somebody").current_dir(&dir.join("one")));
    println!("{:?}", Command::new(&me).arg("a\0b").exec());
    println!("{:?}", Command::new(&me).env("A", "\0").status());
    fs::remove_dir_all(&dir).unwrap();
}
