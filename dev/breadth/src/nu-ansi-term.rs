//# nu-ansi-term = "0.50"
use nu_ansi_term::{AnsiStrings, Color, Style};
fn main() {
    println!("{:?}", Color::Red.paint("red").to_string());
    println!("{:?}", Style::new().bold().on(Color::Rgb(1, 2, 3)).paint("x").to_string());
    let s = [Color::Red.paint("a"), Color::Red.bold().paint("b"), Style::default().paint("c")];
    println!("{:?}", AnsiStrings(&s).to_string());
    println!("{:?}", Color::Fixed(9).underline());
}
