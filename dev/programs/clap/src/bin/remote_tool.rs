//! A git-like tool with nested and external subcommands; exits via clap itself.
use clap::builder::styling::{AnsiColor, Styles};
use clap::{Parser, Subcommand};
use std::ffi::OsString;

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Yellow.on_default().bold())
    .literal(AnsiColor::Green.on_default());

#[derive(Parser, Debug, PartialEq)]
#[command(name = "vcs", bin_name = "vcs", version = "2.0.0-rc.1", author = "The VCS Authors", styles = STYLES,
    about = "A tiny version control front end", subcommand_required = true, arg_required_else_help = true)]
struct Vcs {
    /// Run as if started in PATH
    #[arg(short = 'C', global = true, value_name = "PATH")]
    dir: Option<String>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand, Debug, PartialEq)]
enum Cmd {
    /// Copy a repository
    #[command(arg_required_else_help = true)]
    Clone {
        url: String,
        #[arg(long, value_parser = clap::value_parser!(u16).range(1..=1000))]
        depth: Option<u16>,
        #[arg(long, conflicts_with = "depth")]
        mirror: bool,
    },
    /// Show differences
    Diff {
        #[arg(value_name = "COMMIT")]
        base: Option<String>,
        #[arg(value_name = "COMMIT", requires = "base")]
        head: Option<String>,
        /// Colorize output
        #[arg(long, value_name = "WHEN", default_value = "auto", default_missing_value = "always",
            num_args = 0..=1, require_equals = true, value_parser = ["always", "auto", "never"])]
        color: String,
    },
    /// Manage remotes
    #[command(subcommand, alias = "remotes")]
    Remote(RemoteCmd),
    #[command(external_subcommand)]
    External(Vec<OsString>),
}

#[derive(Subcommand, Debug, PartialEq)]
enum RemoteCmd {
    /// Register a remote
    Add { name: String, url: String },
    /// Forget a remote
    #[command(name = "rm", visible_aliases = ["remove", "delete"])]
    Remove {
        #[arg(num_args = 1..=2, required = true)]
        names: Vec<String>,
        #[arg(short, long, default_value_if("yes", "true", "true"))]
        force: bool,
        #[arg(short, long)]
        yes: bool,
    },
}

fn parse(args: &[&str]) -> Result<Vcs, clap::Error> {
    Vcs::try_parse_from(["vcs"].iter().chain(args))
}

fn main() {
    assert_eq!(
        parse(&["remotes", "add", "origin", "https://example.org"]).unwrap().command,
        Cmd::Remote(RemoteCmd::Add { name: "origin".into(), url: "https://example.org".into() })
    );
    for args in [
        &["clone", "url", "--depth=3", "-C", "/tmp"][..],
        &["diff"],
        &["diff", "a", "b", "--color"],
        &["-C", "x", "diff", "--color=never"],
        &["remote", "rm", "one", "two", "-y"],
        &["bisect", "--start", "-n", "3"],
        &["clone", "url", "--depth", "3", "--mirror"],
        &["clone", "url", "--depth", "1001"],
        &["clone"],
        &["diff", "--color=sometimes"],
        &["remote"],
        &["remote", "ad"],
        &["remote", "rm", "a", "b", "c"],
        &["remote", "add", "origin"],
        &["remote", "--help"],
        &["help", "remote", "rm"],
        &["--version"],
        &[],
    ] {
        println!("$ vcs {}", args.join(" "));
        match parse(args) {
            Ok(Vcs { dir, command: Cmd::External(ext) }) => println!("run external {ext:?} in {dir:?}"),
            Ok(cli) => println!("{cli:?}"),
            Err(e) => println!("[{}] {e}", e.kind()),
        }
    }
    let styled = parse(&["remote", "rm"]).unwrap_err().render();
    println!("ansi: {:?}", styled.ansi().to_string());

    println!("handing over to clap");
    let cli = Vcs::parse_from(["vcs", "clone", "url", "--dept", "5"]);
    println!("not printed: {cli:?}");
}
