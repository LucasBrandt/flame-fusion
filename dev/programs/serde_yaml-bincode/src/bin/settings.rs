//! Settings as yaml, and the same thing in few bytes.
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Settings {
    name: String,
    #[serde(default)]
    max_jobs: Option<u32>,
    env: BTreeMap<String, String>,
    steps: Vec<Step>,
    ratio: f32,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Step {
    Checkout,
    Run(String),
    Upload { path: String, compress: bool },
}

const TEXT: &str = "\
# a build
name: nightly
max-jobs: 4
env: {CI: 'true', LANG: C}
ratio: 0.5
steps:
  - checkout
  - !run |
    make
    make test
  - !upload
    path: out/
    compress: false
";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let s: Settings = serde_yaml_ng::from_str(TEXT)?;
    println!("{s:#?}");
    let out = serde_yaml_ng::to_string(&s)?;
    print!("{out}");
    println!("{}", serde_yaml_ng::from_str::<Settings>(&out)? == s);
    let v: Value = serde_yaml_ng::from_str("a: [1, 2.5, ~, yes, 0x1F]\nb: &x {k: v}\nc: *x\n")?;
    println!("{:?} {:?} {:?}", v["a"], v["c"]["k"], v["missing"].is_null());
    println!("{}", serde_yaml_ng::from_str::<Settings>("name: x\nratio: high\nenv: {}\nsteps: []").unwrap_err());
    println!("{}", serde_yaml_ng::from_str::<Value>("a: b: c").unwrap_err());

    let bytes = postcard::to_allocvec(&s)?;
    println!("{} {:?}", bytes.len(), &bytes[..12]);
    println!("{}", postcard::from_bytes::<Settings>(&bytes)? == s);
    println!("{:?}", postcard::from_bytes::<Settings>(&bytes[..20]));
    println!("{:?}", postcard::to_allocvec(&(300u16, -1i32, Some("x"), [true, false]))?);
    Ok(())
}
