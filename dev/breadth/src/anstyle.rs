//# anstyle = "1"
use anstyle::{Ansi256Color, AnsiColor, Color, Effects, RgbColor, Style};
fn main() {
    let s = Style::new().fg_color(Some(AnsiColor::Red.into())).bold();
    println!("{:?}", format!("{s}error{s:#}"));
    let t = AnsiColor::Green.on(AnsiColor::Black) | Effects::UNDERLINE;
    println!("{:?} {:?}", t.render().to_string(), t.get_effects());
    println!("{:?}", RgbColor(1, 2, 3).on_default().render().to_string());
    println!("{:?} {}", Color::from(Ansi256Color(3)), Style::new().is_plain());
}
