//! The builder API: groups, conflicts, custom parsers, and ArgMatches queries.
use clap::builder::{NonEmptyStringValueParser, PossibleValue, PossibleValuesParser, TypedValueParser};
use clap::error::ErrorKind;
use clap::parser::ValueSource;
use clap::{arg, value_parser, Arg, ArgAction, ArgGroup, ArgMatches, Command};
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

fn parse_size(s: &str) -> Result<u64, String> {
    let split = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let (digits, unit) = s.split_at(split);
    let n: u64 = digits.parse().map_err(|e| format!("{e}"))?;
    let scale = match unit.to_ascii_lowercase().as_str() {
        "" | "b" => 1,
        "k" | "kb" => 1 << 10,
        "m" | "mb" => 1 << 20,
        other => return Err(format!("unknown unit `{other}`")),
    };
    n.checked_mul(scale).ok_or_else(|| "size is too large".to_string())
}

fn cli() -> Command {
    Command::new("served")
        .version("0.3.1")
        .about("Serves a directory over HTTP")
        .after_help("Report bugs to the tracker.")
        .arg(Arg::new("root").value_name("DIR").value_parser(value_parser!(PathBuf)).default_value(".").help("Directory to serve"))
        .arg(arg!(-p --port <PORT> "Port to listen on").value_parser(value_parser!(u16).range(1024..)).default_value("8080"))
        .arg(arg!(--host <ADDR> "Address to bind").value_parser(value_parser!(IpAddr)).default_value("127.0.0.1"))
        .arg(Arg::new("max-body").long("max-body").value_name("SIZE").value_parser(parse_size).help("Largest accepted request"))
        .arg(Arg::new("header").short('H').long("header").num_args(2).value_names(["NAME", "VALUE"]).action(ArgAction::Append)
            .value_parser(NonEmptyStringValueParser::new()).help("Extra response header"))
        .arg(Arg::new("log").long("log").value_parser(PossibleValuesParser::new([
                PossibleValue::new("off"), PossibleValue::new("short").help("one line"), PossibleValue::new("full").alias("all"),
            ]).map(|s| s.to_uppercase())).default_missing_value("short").num_args(0..=1).require_equals(true))
        .arg(Arg::new("cert").long("cert").requires("key").value_name("FILE"))
        .arg(Arg::new("key").long("key").requires("cert").value_name("FILE"))
        .arg(arg!(--http2 "Force HTTP/2").conflicts_with("http1"))
        .arg(arg!(--http1 "Force HTTP/1.1"))
        .arg(Arg::new("no-index").long("no-index").action(ArgAction::SetFalse).help("Hide directory listings"))
        .group(ArgGroup::new("tls").args(["cert", "key"]).multiple(true))
}

fn describe(m: &ArgMatches) {
    let addr = SocketAddr::new(*m.get_one("host").unwrap(), *m.get_one("port").unwrap());
    println!("  serving {:?} on {addr}", m.get_one::<PathBuf>("root").unwrap());
    println!("  port came from {:?}, set by user: {}", m.value_source("port").unwrap(), m.value_source("port") == Some(ValueSource::CommandLine));
    println!("  max body {:?}, log {:?}, index {}", m.get_one::<u64>("max-body"), m.get_one::<String>("log"), m.get_flag("no-index"));
    if let Some(headers) = m.get_occurrences::<String>("header") {
        for pair in headers {
            println!("  header {}", pair.cloned().collect::<Vec<_>>().join(": "));
        }
    }
    println!("  tls {} http2 {} indices {:?}", m.contains_id("tls"), m.get_flag("http2"), m.indices_of("header").map(|i| i.collect::<Vec<_>>()));
}

fn main() {
    cli().debug_assert();
    let runs: [&[&str]; 14] = [
        &[],
        &["public", "-p9000", "--host", "::1", "--max-body=16k", "--log"],
        &["-H", "X-A", "1", "--header", "X-B", "2", "--log=all", "--no-index", "--cert", "c.pem", "--key", "k.pem", "--http2"],
        &["--port", "80"],
        &["--port", "http"],
        &["--host", "localhost"],
        &["--max-body", "12q"],
        &["--max-body", "99999999999999999999"],
        &["-H", "X-A"],
        &["-H", "", "v"],
        &["--log=loud"],
        &["--cert", "c.pem"],
        &["--http1", "--http2"],
        &["--prot", "9000"],
    ];
    let mut usage_errors = 0;
    for args in runs {
        println!("$ served {}", args.join(" "));
        match cli().no_binary_name(true).try_get_matches_from(args) {
            Ok(m) => describe(&m),
            Err(e) => {
                usage_errors += 1;
                print!("{:?}: {e}", e.kind());
                for (kind, value) in e.context().filter(|(k, _)| k.as_str().is_some_and(|s| s.contains("Invalid"))) {
                    println!("  context {kind} = {value}");
                }
            }
        }
    }
    println!("{}", cli().render_long_help());
    println!("{}", cli().render_usage());
    print!("{}", cli().render_version());
    let mut cmd = cli();
    let custom = cmd.error(ErrorKind::ValueValidation, format!("{usage_errors} bad invocations"));
    println!("{}", custom.render());
    custom.exit();
}
