// Greedy and minimum-raggedness line breaking, justification, columns and boxes.

use std::borrow::Cow;
use std::fmt::Write as _;

const TEXT: &str = "In olden times when wishing still helped one, there lived a king whose daughters \
were all beautiful; and the youngest was so beautiful that the sun itself, which has seen so much, \
was astonished whenever it shone in her face.  Close by the king's castle lay a great dark forest, \
and under an old lime-tree in the forest was a well.";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Align {
    Left,
    Right,
    Center,
    Justify,
}

struct Line<'t> {
    words: Vec<&'t str>,
    last: bool,
}

impl<'t> Line<'t> {
    fn natural_width(&self) -> usize {
        self.words.iter().map(|w| w.chars().count()).sum::<usize>() + self.words.len().saturating_sub(1)
    }

    fn render(&self, width: usize, align: Align) -> String {
        let joined = self.words.join(" ");
        match align {
            Align::Left => format!("{joined:<width$}"),
            Align::Right => format!("{joined:>width$}"),
            Align::Center => format!("{joined:^width$}"),
            Align::Justify if self.last || self.words.len() == 1 => format!("{:<1$}", joined, width),
            Align::Justify => {
                let gaps = self.words.len() - 1;
                let spare = width.saturating_sub(self.natural_width());
                let mut out = String::with_capacity(width);
                for (i, word) in self.words.iter().enumerate() {
                    out.push_str(word);
                    if i < gaps {
                        let extra = spare / gaps + usize::from(i < spare % gaps);
                        out.extend(std::iter::repeat_n(' ', 1 + extra));
                    }
                }
                out
            }
        }
    }
}

trait Breaker {
    fn name(&self) -> Cow<'static, str>;
    /// Returns the index after the last word of each line.
    fn breaks(&self, lengths: &[usize], width: usize) -> Vec<usize>;

    fn layout<'t>(&self, text: &'t str, width: usize) -> Vec<Line<'t>> {
        let words: Vec<&'t str> = text.split_whitespace().collect();
        let lengths: Vec<usize> = words.iter().map(|w| w.chars().count()).collect();
        let mut start = 0;
        let ends = self.breaks(&lengths, width);
        let n = ends.len();
        ends.into_iter()
            .enumerate()
            .map(|(i, end)| {
                let line = Line { words: words[start..end].to_vec(), last: i + 1 == n };
                start = end;
                line
            })
            .collect()
    }
}

struct Greedy;

impl Breaker for Greedy {
    fn name(&self) -> Cow<'static, str> {
        "greedy".into()
    }

    fn breaks(&self, lengths: &[usize], width: usize) -> Vec<usize> {
        let mut out = vec![];
        let mut used = 0;
        for (i, &len) in lengths.iter().enumerate() {
            if used > 0 && used + 1 + len > width {
                out.push(i);
                used = len;
            } else {
                used += len + (used > 0) as usize;
            }
        }
        if !lengths.is_empty() {
            out.push(lengths.len());
        }
        out
    }
}

struct Optimal {
    exponent: u32,
}

impl Breaker for Optimal {
    fn name(&self) -> Cow<'static, str> {
        Cow::Owned(format!("optimal^{}", self.exponent))
    }

    fn breaks(&self, lengths: &[usize], width: usize) -> Vec<usize> {
        let n = lengths.len();
        let mut best = vec![(u64::MAX, usize::MAX); n + 1];
        best[n] = (0, n);
        for i in (0..n).rev() {
            let mut w = 0;
            for j in i..n {
                w += lengths[j] + if j > i { 1 } else { 0 };
                if w > width && j > i {
                    break;
                }
                let slack = width.saturating_sub(w) as u64;
                let penalty = if j + 1 == n { 0 } else { slack.pow(self.exponent) };
                let total = penalty.saturating_add(best[j + 1].0);
                if total < best[i].0 {
                    best[i] = (total, j + 1);
                }
            }
        }
        let mut out = vec![];
        let mut at = 0;
        while at < n {
            at = best[at].1;
            out.push(at);
        }
        out
    }
}

fn raggedness(lines: &[Line<'_>], width: usize) -> usize {
    match lines {
        [] => 0,
        [init @ .., _last] => init.iter().map(|l| (width - l.natural_width().min(width)).pow(2)).sum(),
    }
}

fn boxed(title: &str, body: &[String]) -> String {
    let inner = body.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(title.chars().count() + 2);
    let mut s = String::new();
    writeln!(s, "┌{:─^inner$}┐", format!(" {title} ")).unwrap();
    for line in body {
        writeln!(s, "│{line:inner$}│").unwrap();
    }
    write!(s, "└{}┘", "─".repeat(inner)).unwrap();
    s
}

fn side_by_side(blocks: &[Vec<String>], gutter: &str) -> String {
    let rows = blocks.iter().map(Vec::len).max().unwrap_or_default();
    let widths: Vec<usize> =
        blocks.iter().map(|b| b.iter().map(|l| l.chars().count()).max().unwrap_or(0)).collect();
    (0..rows)
        .map(|r| {
            blocks
                .iter()
                .zip(&widths)
                .map(|(b, &w)| format!("{:w$}", b.get(r).map_or("", |s| s.as_str())))
                .collect::<Vec<_>>()
                .join(gutter)
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn hyphenate(word: &str, max: usize) -> Cow<'_, str> {
    if word.chars().count() <= max {
        return Cow::Borrowed(word);
    }
    let chars: Vec<char> = word.chars().collect();
    let parts: Vec<String> = chars.chunks(max - 1).map(|c| c.iter().collect()).collect();
    Cow::Owned(parts.join("- "))
}

fn main() {
    let breakers: Vec<Box<dyn Breaker>> = vec![Box::new(Greedy), Box::new(Optimal { exponent: 2 }), Box::new(Optimal { exponent: 3 })];
    for width in [28, 40, 61] {
        for b in &breakers {
            let lines = b.layout(TEXT, width);
            println!("{:>10} at {width}: {} lines, raggedness {}", b.name(), lines.len(), raggedness(&lines, width));
        }
    }

    for align in [Align::Left, Align::Right, Align::Center, Align::Justify] {
        println!("{align:?}");
        for line in breakers[1].layout(TEXT, 44) {
            println!("  |{}|", line.render(44, align));
        }
    }

    let columns: Vec<Vec<String>> = breakers
        .iter()
        .take(2)
        .map(|b| b.layout(TEXT, 24).iter().map(|l| l.render(24, Align::Justify)).collect())
        .collect();
    println!("{}", side_by_side(&columns, " ┃ "));

    let unicode = "Zwölf Boxkämpfer jagen Viktor quer über den großen Sylter Deich — naïveté, façade, Ωmega";
    let lines: Vec<String> = Greedy.layout(unicode, 22).iter().map(|l| l.render(22, Align::Center)).collect();
    println!("{}", boxed("Übung", &lines));

    let long = "Donaudampfschifffahrtsgesellschaftskapitän sagt nein";
    let split: String = long.split(' ').map(|w| hyphenate(w, 12)).collect::<Vec<_>>().join(" ");
    for l in Greedy.layout(&split, 12) {
        println!("[{}]", l.render(12, Align::Left));
    }
    println!("{}", matches!(hyphenate("short", 9), Cow::Borrowed(_)));
    println!("{}", Greedy.layout("   ", 10).len());
    println!("{}", boxed("empty", &[]));
}
