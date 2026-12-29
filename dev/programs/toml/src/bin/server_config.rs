//! Load an application configuration from TOML into typed structs and validate it.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

const CONFIG: &str = r#"
# Main configuration
title = "Gateway"
workers = 0x10
max_body = 1_048_576
motd = """
Welcome to \
    the "gateway"!
Second line."""
log_dir = 'C:\logs\gateway'

[server]
host = "127.0.0.1"
port = 8080
timeouts = { read = 2.5, write = 1e1 }

[database]
url = "postgres://localhost/app"
pool = { min = 2, max = 8 }

[[route]]
path = "/"
target = "static"

[[route]]
path = "/api"
target = { proxy = { upstream = "10.0.0.5:9000" } }
methods = ["GET", "POST"]

[features]
"rate limit" = true
tracing.level = "debug"
"#;

#[derive(Debug, Deserialize)]
struct Config {
    title: String,
    workers: usize,
    max_body: u64,
    motd: String,
    log_dir: PathBuf,
    server: Server,
    database: Option<Database>,
    #[serde(rename = "route", default)]
    routes: Vec<Route>,
    features: BTreeMap<String, toml::Value>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Server {
    host: IpAddr,
    port: u16,
    #[serde(default)]
    timeouts: BTreeMap<String, f64>,
}

#[derive(Debug, Deserialize)]
struct Database {
    url: String,
    pool: BTreeMap<String, u32>,
}

#[derive(Debug, Deserialize)]
struct Route {
    path: String,
    target: Target,
    #[serde(default = "any_method")]
    methods: Vec<String>,
}

fn any_method() -> Vec<String> {
    vec!["*".to_owned()]
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Target {
    Static,
    Proxy { upstream: SocketAddr },
}

fn main() -> Result<(), toml::de::Error> {
    let config: Config = toml::from_str(CONFIG)?;
    println!("{} with {} workers, max body {}", config.title, config.workers, config.max_body);
    println!("motd: {:?}\nlogs: {}", config.motd, config.log_dir.display());
    println!("listen on {}", SocketAddr::new(config.server.host, config.server.port));
    println!("timeouts: {:?}", config.server.timeouts);
    if let Some(Database { url, pool }) = &config.database {
        println!("db {url} pool {}..={}", pool["min"], pool["max"]);
    }
    for Route { path, target, methods } in &config.routes {
        println!("{path:<6} {:<12} {target:?}", methods.join("|"));
    }
    println!("{:#?}", config.features);

    // A typo in the file is reported with the offending line.
    let broken = CONFIG.replace("port = 8080", "port = 80800");
    let config: Config = toml::from_str(&broken)?;
    println!("never printed: {}", config.title);
    Ok(())
}
