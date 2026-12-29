use clap::{CommandFactory, Parser, Subcommand, ValueEnum};

/// Greets people
#[derive(Parser, Debug)]
#[command(name = "greet", version = "1.0")]
struct Args {
    /// Who
    #[arg(short, long)]
    name: Option<String>,
    /// How often
    #[arg(short, long, default_value_t = 1)]
    count: u8,
    #[arg(long, value_enum, default_value_t = Tone::Plain)]
    tone: Tone,
    #[command(subcommand)]
    what: Option<What>,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq)]
enum Tone {
    Plain,
    /// With an exclamation mark
    Loud,
}

#[derive(Subcommand, Debug)]
enum What {
    /// Adds numbers
    Add { numbers: Vec<i64> },
    Quit,
}

fn main() {
    let lines: [&[&str]; 11] = [
        &["-n", "Bo", "-c", "2"],
        &["--tone=loud", "add", "1", "-2", "3"],
        &["quit"],
        &["--tone", "rude"],
        &["-c", "300"],
        &["-c", "x"],
        &["--bogus"],
        &["--nam", "Bo"],
        &["ad"],
        &["--version"],
        &["add", "--help"],
    ];
    for line in lines {
        println!("== {}", line.join(" "));
        match Args::try_parse_from(std::iter::once("greet").chain(line.iter().copied())) {
            Ok(args) => {
                println!("{args:?}");
                if let Some(What::Add { numbers }) = &args.what {
                    println!("{}", numbers.iter().sum::<i64>());
                }
            }
            Err(e) => println!("{:?} {}\n{}", e.kind(), e.exit_code(), e),
        }
    }
    println!("{}", Args::command().render_long_help());
}
