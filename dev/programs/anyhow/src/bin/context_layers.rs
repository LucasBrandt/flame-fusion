//! context / with_context on Result and Option, and the ways to print an error.
use anyhow::{anyhow, Context, Result};
use std::collections::BTreeMap;

type Files = BTreeMap<&'static str, &'static str>;

#[derive(Debug)]
struct Settings {
    port: u16,
    ratio: f32,
    include: Option<Box<Settings>>,
}

fn read<'a>(files: &'a Files, name: &str) -> Result<&'a str> {
    files.get(name).copied().with_context(|| format!("no such file: {name}"))
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.split(';').filter_map(|kv| kv.split_once('=')).find(|(k, _)| *k == key).map(|(_, v)| v)
}

fn load(files: &Files, name: &str) -> Result<Settings> {
    let text = read(files, name).context("reading settings")?;
    let port = field(text, "port")
        .context("missing `port`")?
        .parse()
        .with_context(|| format!("invalid port in {name}"))?;
    let ratio = match field(text, "ratio") {
        Some(r) => r.parse().map_err(|e| anyhow!("ratio {r:?}: {e}"))?,
        None => 1.0,
    };
    let include = field(text, "include")
        .map(|other| load(files, other).with_context(|| format!("in file included from {name}")))
        .transpose()?
        .map(Box::new);
    Ok(Settings { port, ratio, include })
}

fn main() -> Result<()> {
    let files: Files = [
        ("main", "port=80;ratio=0.5;include=extra"),
        ("extra", "port=81"),
        ("noport", "ratio=2"),
        ("badport", "port=eighty"),
        ("badratio", "port=1;ratio=x1"),
        ("deep", "port=1;include=deeper"),
        ("deeper", "port=2;include=badport"),
        ("dangling", "port=3;include=nowhere"),
    ]
    .into();

    println!("{:#?}", load(&files, "main")?);
    for name in ["noport", "badport", "badratio", "deep", "dangling", "nowhere"] {
        let err = match load(&files, name) {
            Ok(s) => {
                println!("{name}: {s:?}");
                continue;
            }
            Err(e) => e,
        };
        println!("=== {name}");
        println!("display:   {err}");
        println!("alternate: {err:#}");
        println!("debug:     {err:?}");
        println!("root:      {}", err.root_cause());
        println!("length:    {}", err.chain().len());
    }

    let err = load(&files, "badport").unwrap_err();
    println!("pretty debug: {err:#?}");
    let err = err.context("outermost").context(404);
    println!("{:?}", err.chain().map(|c| c.to_string()).collect::<Vec<_>>());
    println!("reversed: {:?}", err.chain().rev().map(|c| c.to_string()).collect::<Vec<_>>());

    let total: u32 = ["1", "2", "3"]
        .iter()
        .map(|s| s.parse::<u32>().with_context(|| format!("item {s}")))
        .sum::<Result<u32>>()?;
    println!("total {total}");
    load(&files, "deep").context("starting service")?;
    println!("unreachable");
    Ok(())
}
