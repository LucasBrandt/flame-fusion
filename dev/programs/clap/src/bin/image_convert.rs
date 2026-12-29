//! Flattened argument structs, custom value types, env-free defaults and groups.
use clap::{ArgGroup, Args, CommandFactory, FromArgMatches, Parser, ValueHint};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Size { w: u32, h: u32 }

#[derive(Debug)]
enum SizeError { MissingX, Number(std::num::ParseIntError), Zero }

impl fmt::Display for SizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SizeError::MissingX => f.write_str("expected WIDTHxHEIGHT"),
            SizeError::Number(e) => write!(f, "bad dimension: {e}"),
            SizeError::Zero => f.write_str("dimensions must be non-zero"),
        }
    }
}
impl std::error::Error for SizeError {}

impl FromStr for Size {
    type Err = SizeError;
    fn from_str(s: &str) -> Result<Self, SizeError> {
        let (w, h) = s.split_once('x').ok_or(SizeError::MissingX)?;
        let (w, h) = (w.parse().map_err(SizeError::Number)?, h.parse().map_err(SizeError::Number)?);
        if w == 0 || h == 0 { Err(SizeError::Zero) } else { Ok(Size { w, h }) }
    }
}

fn percent(s: &str) -> Result<f32, String> {
    let v: f32 = s.trim_end_matches('%').parse().map_err(|_| format!("`{s}` is not a number"))?;
    if (0.0..=100.0).contains(&v) { Ok(v / 100.0) } else { Err(format!("{v} is not between 0 and 100")) }
}

fn key_value(s: &str) -> Result<(String, i64), Box<dyn std::error::Error + Send + Sync>> {
    let (k, v) = s.split_once('=').ok_or_else(|| format!("no `=` found in `{s}`"))?;
    Ok((k.to_string(), v.parse()?))
}

/// Convert images between formats
///
/// Reads one or more input files, applies the requested edits in a fixed order
/// (resize, rotate, sharpen) and writes the result.
#[derive(Debug, Parser)]
#[command(name = "convert", version, group(ArgGroup::new("target").required(true).args(["output", "in_place"])))]
struct Cli {
    /// Files to read
    #[arg(required = true, value_hint = ValueHint::FilePath)]
    inputs: Vec<String>,
    /// Where to write the result
    #[arg(short, long, value_name = "FILE")]
    output: Option<String>,
    /// Overwrite the inputs
    #[arg(short, long)]
    in_place: bool,
    #[command(flatten)]
    edits: Edits,
    /// Encoder option such as `level=9`
    #[arg(short = 'D', value_parser = key_value, value_name = "KEY=INT")]
    defines: Vec<(String, i64)>,
    /// Arguments handed to the viewer
    #[arg(last = true)]
    viewer: Vec<String>,
}

#[derive(Debug, Args)]
#[command(next_help_heading = "Edits")]
struct Edits {
    /// Resize to WIDTHxHEIGHT
    #[arg(long, short = 's')]
    resize: Option<Size>,
    /// Rotate by this many degrees; may be negative
    #[arg(long, allow_negative_numbers = true, default_value_t = 0)]
    rotate: i32,
    /// Encoder quality
    #[arg(long, value_parser = percent, default_value = "85%", long_help = "Encoder quality.\n\nHigher keeps more detail; ignored by lossless formats.")]
    quality: f32,
    #[arg(long, hide = true)]
    debug_overlay: bool,
}

fn main() {
    let lines = [
        "a.png -o b.jpg", "a.png b.png -i --resize 640x480 --rotate -90 --quality 50 -Dlevel=9 -D fast=-1 -- viewer --fullscreen",
        "a.png", "a.png -i -o x", "a.png -i -s 640", "a.png -i -s 640xx", "a.png -i -s 0x5", "a.png -i --quality 120%", "a.png -i --quality=high",
        "a.png -i -Dlevel", "a.png -i -Dlevel=hi", "a.png -i --rotate 1.5", "-i", "a.png -i --resize 1x1 --resize 2x2", "a.png -iz", "-h",
    ];
    for line in lines {
        println!("$ convert {line}");
        match Cli::try_parse_from(format!("convert {line}").split(' ')) {
            Ok(cli) => println!("{cli:#?}"),
            Err(e) => println!("{e}"),
        }
    }
    println!("{}", Cli::command().render_long_help());
    let names: Vec<_> = Cli::command().get_arguments().map(|a| format!("{}:{:?}", a.get_id(), a.get_short())).collect();
    println!("{}", names.join(" "));

    let m = Cli::command().get_matches_from(["convert", "z.gif", "-i"]);
    let mut cli = Cli::from_arg_matches(&m).unwrap();
    cli.update_from(["convert", "z.gif", "-i", "--rotate", "45"]);
    println!("{} {:?} in_place={}", cli.edits.rotate, cli.inputs, cli.in_place);
}
