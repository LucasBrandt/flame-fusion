//! Interop: std errors, Box<dyn Error>, anyhow::Ok, format_err, panicking on errors.
use anyhow::{anyhow, ensure, format_err, Context};
use std::error::Error as StdError;
use std::fmt;

#[derive(Debug)]
struct TaskFailed {
    task: String,
    attempts: Vec<u32>,
    cause: Box<dyn StdError + Send + Sync>,
}

impl fmt::Display for TaskFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "task {} failed after {} attempts", self.task, self.attempts.len())?;
        if f.alternate() {
            write!(f, " (delays {:?})", self.attempts)?;
        }
        Ok(())
    }
}

impl StdError for TaskFailed {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&*self.cause)
    }
}

fn retry<T>(
    task: &str,
    limit: u32,
    mut action: impl FnMut(u32) -> anyhow::Result<T>,
) -> Result<T, TaskFailed> {
    let mut attempts = Vec::new();
    loop {
        let n = attempts.len() as u32 + 1;
        match action(n) {
            Ok(v) => return Ok(v),
            Err(cause) if n >= limit => {
                attempts.push(0);
                return Err(TaskFailed { task: task.into(), attempts, cause: cause.into() });
            }
            Err(e) => {
                println!("  {task} attempt {n}: {e}");
                attempts.push(10 << n);
            }
        }
    }
}

fn legacy(flag: bool) -> Result<u8, Box<dyn StdError>> {
    if flag {
        Err("legacy string error")?;
    }
    Ok(1)
}

fn library_call(n: i32) -> Result<i32, fmt::Error> {
    if n % 2 == 0 { Ok(n / 2) } else { Err(fmt::Error) }
}

fn main() {
    let ok = retry("compile", 3, |n| {
        ensure!(n == 3, "object {n} missing");
        Ok(n * 100)
    });
    println!("{:?}", ok.unwrap());

    let failed = retry("upload", 2, |n| -> anyhow::Result<()> {
        library_call(n as i32 * 2 + 1).context("encoding").with_context(|| format!("chunk {n}"))?;
        anyhow::Ok(())
    });
    let err = anyhow::Error::new(failed.unwrap_err()).context("nightly job");
    println!("{err}\n{err:#}\n{err:?}");
    for (i, cause) in err.chain().enumerate() {
        println!("{i}: {cause}");
    }
    println!("attempts: {:?}", err.downcast_ref::<TaskFailed>().map(|t| &t.attempts));

    println!("{:?}", legacy(false).unwrap());
    println!("{:?}", legacy(true).map_err(|e| anyhow!(e.to_string()).context("from legacy")));

    let closure = || {
        let n: i32 = "42".trim().parse()?;
        let c = char::from_digit(7, 10).context("digit")?;
        anyhow::Ok((n, c))
    };
    println!("{:?}", closure().unwrap());

    let name = "inline";
    let errors = [anyhow!("literal"), anyhow!("captured {name}"), anyhow!("{0}-{0}-{1:?}", 1, 'x'),
        format_err!("format_err {:>5}", 3), anyhow!(fmt::Error), anyhow!(String::from("a {string}"))];
    for e in &errors {
        println!("{e} / {e:?} / source={}", e.source().is_some());
    }
    let std_ref: &(dyn StdError + Send + Sync) = errors[4].as_ref();
    println!("{} {}", std_ref, std_ref.is::<fmt::Error>());
    println!("reallocated: {}", errors.into_iter().reduce(|a, b| a.context(b)).unwrap());

    let value: i32 = library_call(7).context("odd input").context("halving 7").unwrap();
    println!("never {value}");
}
