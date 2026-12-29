//# termcolor = "1"
use std::io::Write;
use termcolor::{Ansi, Buffer, Color, ColorSpec, NoColor, WriteColor};
fn main() -> std::io::Result<()> {
    let mut b = Ansi::new(vec![]);
    b.set_color(ColorSpec::new().set_fg(Some(Color::Green)).set_bold(true))?;
    write!(b, "green")?;
    b.reset()?;
    println!("{:?}", String::from_utf8(b.into_inner()));
    let mut n = NoColor::new(vec![]);
    n.set_color(ColorSpec::new().set_fg(Some(Color::Rgb(1, 2, 3))))?;
    writeln!(n, "x")?;
    println!("{:?} {:?}", n.into_inner(), "ansi256".parse::<Color>().map_err(|e| e.to_string()));
    println!("{} {:?}", Buffer::ansi().supports_color(), "7".parse::<Color>());
    Ok(())
}
