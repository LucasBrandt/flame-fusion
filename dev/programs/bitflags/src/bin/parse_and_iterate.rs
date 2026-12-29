//! Text format round trips, parse errors, iter / iter_names and unknown bits.
use bitflags::{bitflags, parser, Flags};
use std::str::FromStr;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    struct Style: u32 {
        const BOLD = 1;
        const ITALIC = 1 << 1;
        const UNDERLINE = 1 << 2;
        const STRIKE = 1 << 3;
        const BLINK = 1 << 6;
        const FANCY = Self::BOLD.bits() | Self::ITALIC.bits() | Self::UNDERLINE.bits();
        const PLAIN = 0;
    }
}

impl FromStr for Style {
    type Err = parser::ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parser::from_str(s)
    }
}

impl std::fmt::Display for Style {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        parser::to_writer(self, f)
    }
}

/// Works for every flags type with 32 bits.
fn table<F: Flags<Bits = u32>>(value: &F) -> String {
    let mut cells = Vec::new();
    for flag in F::FLAGS {
        let sign = if value.contains(F::from_bits_retain(flag.value().bits())) { '+' } else { '-' };
        cells.push(format!("{sign}{}={:#x}", flag.name(), flag.value().bits()));
    }
    cells.join(" ")
}

fn main() {
    let inputs = [
        "BOLD", "BOLD | ITALIC", "FANCY|BLINK", "  STRIKE  |  0x40 ", "0x100", "", "PLAIN", "BOLD | BOLD", "bold",
        "BOLD |", "BOLD ITALIC", "0xzz", "0x1ffffffff", "12",
    ];
    let mut errors = Vec::new();
    for text in inputs {
        match text.parse::<Style>() {
            Ok(style) => {
                let again: Style = style.to_string().parse().unwrap();
                println!("{text:?} => {style} bits={:#b} same={}", style.bits(), again == style);
            }
            Err(e) => {
                println!("{text:?} => {e} / {e:?}");
                errors.push(e);
            }
        }
    }

    let style = Style::FANCY | Style::BLINK;
    println!("{}", table(&style));
    println!("iter:       {:?}", style.iter().map(|f| f.bits()).collect::<Vec<_>>());
    println!("iter_names: {:?}", style.iter_names().collect::<Vec<_>>());
    for flag in Style::BOLD | Style::STRIKE {
        println!("into_iter {flag:?}");
    }
    let mut names = style.iter_names();
    println!("{:?}, remaining {:?}", names.next(), names.remaining());

    println!("-- unknown bits");
    let raw = 0b1000_0000_1001;
    println!("from_bits          {:?}", Style::from_bits(raw));
    println!("from_bits ok       {:?}", Style::from_bits(0b1001));
    println!("from_bits_truncate {:?}", Style::from_bits_truncate(raw));
    let kept = Style::from_bits_retain(raw);
    println!("from_bits_retain   {kept:?} / {kept}");
    println!("contains_unknown   {}", kept.contains_unknown_bits());
    println!("pieces             {:?}", kept.iter().collect::<Vec<_>>());
    println!("complement         {:?}", !kept);
    println!("is_all             {} {}", Style::all().is_all(), Style::from_bits_retain(u32::MAX).is_all());
    println!("truncated / strict");
    let mut text = String::new();
    parser::to_writer_truncate(&kept, &mut text).unwrap();
    println!("  {text}");
    text.clear();
    parser::to_writer_strict(&(kept | Style::FANCY), &mut text).unwrap();
    println!("  {text}");
    println!("  {:?}", parser::from_str_truncate::<Style>("BOLD | 0x800").map(|s| s.bits()));
    println!("  {}", parser::from_str_strict::<Style>("BOLD | 0x2").unwrap_err());

    println!("-- names");
    for name in ["ITALIC", "FANCY", "PLAIN", "italic", ""] {
        println!("{name:?}: {:?}", Style::from_name(name));
    }
    let collected: Style = ["BOLD", "NOPE", "BLINK"].iter().filter_map(|n| Style::from_name(n)).collect();
    println!("{collected:?} default={:?}", Style::default());
    let mut extended = Style::STRIKE;
    extended.extend([Style::BOLD, Style::ITALIC]);
    println!("{extended:?}");

    println!("{} errors", errors.len());
    let strict: Result<Style, _> = "UNDERLINE | WAVY".parse();
    println!("{}", strict.expect("known style names"));
}
