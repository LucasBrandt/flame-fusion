//! Treat a Cargo-like manifest as an untyped toml::Table: inspect, edit, write back.
use toml::{map::Map, toml, Table, Value};

fn describe(value: &Value, depth: usize) {
    let pad = "  ".repeat(depth);
    match value {
        Value::Table(t) => {
            for (key, v) in t {
                println!("{pad}{key}: {}", v.type_str());
                describe(v, depth + 1);
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                println!("{pad}[{i}] {}", v.type_str());
                describe(v, depth + 1);
            }
        }
        scalar => println!("{pad}= {scalar}"),
    }
}

fn bump_minor(version: &str) -> Option<String> {
    let mut parts = version.split('.').map(|p| p.parse::<u32>().ok());
    let (major, minor) = (parts.next()??, parts.next()??);
    Some(format!("{major}.{}.0", minor + 1))
}

fn main() {
    let mut manifest: Table = r#"
        [package]
        name = "demo"
        version = "1.4.2"
        published = 2024-02-29T12:30:00Z
        authors = ["A <a@x.org>", "B"]

        [dependencies]
        serde = { version = "1", features = ["derive"] }
        log = "0.4"

        [profile.release]
        lto = true
        opt-level = 3
        ratio = 0.75
    "#
    .parse()
    .expect("valid manifest");

    describe(&Value::Table(manifest.clone()), 0);

    let version = manifest["package"]["version"].as_str().and_then(bump_minor).unwrap();
    println!("new version: {version}");
    manifest["package"]["version"] = Value::String(version);

    let deps = manifest.get_mut("dependencies").and_then(Value::as_table_mut).unwrap();
    println!("removed: {:?}", deps.remove("log"));
    println!("removed: {:?}", deps.remove("rand"));
    deps.insert("toml".into(), Value::from("1.0"));
    let mut local = Map::new();
    local.insert("path".to_string(), Value::from("../core"));
    local.insert("optional".to_string(), Value::from(true));
    deps.insert("core".into(), local.into());
    if let Some(features) = deps["serde"].get_mut("features").and_then(|f| f.as_array_mut()) {
        features.push("rc".into());
        features.extend((1..3).map(|n| Value::from(format!("extra{n}"))));
    }

    let extra = toml! {
        [package.metadata]
        dates = [1979-05-27, 07:32:00]
        nested = { "quoted key" = -17 }

        [[bin]]
        name = "one"

        [[bin]]
        name = "two"
    };
    for (key, value) in extra {
        match (manifest.get_mut(&key), value) {
            (Some(Value::Table(existing)), Value::Table(new)) => existing.extend(new),
            (_, value) => {
                manifest.insert(key, value);
            }
        }
    }

    println!("---- compact\n{manifest}");
    let pretty = toml::to_string_pretty(&manifest).unwrap();
    println!("---- pretty\n{pretty}");
    let reread: Table = toml::from_str(&pretty).unwrap();
    println!("identical: {}", reread == manifest);

    let release = &manifest["profile"]["release"];
    println!("{:?} {:?} {:?}", release["lto"].as_bool(), release["opt-level"].as_integer(), release["ratio"].as_float());
    println!("int as float: {:?}", release["opt-level"].as_float());
    println!("published: {:?}", manifest["package"]["published"].as_datetime().map(|d| d.to_string()));
    println!("same type: {}", release["lto"].same_type(&Value::Boolean(false)));
    println!("missing: {:?}", release.get("debug"));
    println!("{}", release["debug"]);
}
