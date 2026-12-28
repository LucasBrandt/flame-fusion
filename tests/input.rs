// exit: 3
use std::io::{self, BufRead, Read, Write};
use std::process;
fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut first = String::new();
    stdin.lock().read_line(&mut first)?;
    let n: usize = first.trim().parse().unwrap();
    let mut rows: Vec<Vec<i64>> = Vec::with_capacity(n);
    for line in stdin.lock().lines().take(n) {
        rows.push(line?.split_whitespace().map(|x| x.parse().unwrap()).collect());
    }
    let mut rest = String::new();
    io::stdin().read_to_string(&mut rest)?;
    let out = io::stdout();
    let mut out = io::BufWriter::new(out.lock());
    for r in &rows {
        writeln!(out, "{}", r.iter().sum::<i64>())?;
    }
    write!(out, "{}", rest.to_uppercase())?;
    out.flush()?;
    if rows.len() > 1 {
        eprintln!("leaving");
        process::exit(3);
    }
    Ok(())
}
