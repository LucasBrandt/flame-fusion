// The same macros in crates of every edition (m2015 ..), used by crates of every edition (u2015 ..): which edition decides?
// (rustc: `Span::edition`, and `Span::to` for what is made of the words of both.)
fn main() {
    u2015::run();
    u2018::run();
    u2021::run();
    u2024::run();
    u2018::more();
    u2021::more();
    u2024::more();
}
