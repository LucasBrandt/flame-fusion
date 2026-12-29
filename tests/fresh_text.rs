use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::io::{self, BufWriter, Write};

fn normalize(s: &str) -> Cow<'_, str> {
    if s.contains("\r\n") || s.contains('\t') { Cow::Owned(s.replace("\r\n", "\n").replace('\t', "    ")) } else { s.into() }
}

fn wrap(text: &str, width: usize) -> Vec<Cow<'_, str>> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut start = None::<usize>;
        let mut end = 0;
        let mut len = 0;
        for word in paragraph.split_whitespace() {
            let at = word.as_ptr() as usize - paragraph.as_ptr() as usize;
            let n = word.chars().count();
            if n > width {
                if let Some(s) = start.take() {
                    lines.push(Cow::Borrowed(&paragraph[s..end]));
                }
                let chars: Vec<char> = word.chars().collect();
                for chunk in chars.chunks(width - 1) {
                    let mut piece: String = chunk.iter().collect();
                    if chunk.len() == width - 1 {
                        piece.push('-');
                    }
                    lines.push(Cow::Owned(piece));
                }
                len = 0;
                continue;
            }
            match start {
                Some(s) if len + 1 + n > width => {
                    lines.push(paragraph[s..end].into());
                    start = Some(at);
                    len = n;
                }
                Some(_) => len += 1 + n,
                None => {
                    start = Some(at);
                    len = n;
                }
            }
            end = at + word.len();
        }
        lines.push(start.map_or(Cow::Borrowed(""), |s| Cow::Borrowed(&paragraph[s..end])));
    }
    lines
}

fn justify(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split_ascii_whitespace().collect();
    let [first, rest @ ..] = words.as_slice() else { return String::new() };
    if rest.is_empty() {
        return first.to_string();
    }
    let letters: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = rest.len();
    let spaces = width.saturating_sub(letters).max(gaps);
    let mut out = String::from(*first);
    for (i, w) in rest.iter().enumerate() {
        let n = spaces / gaps + usize::from(i < spaces % gaps);
        out.extend(std::iter::repeat_n(' ', n));
        out += w;
    }
    out
}

#[derive(Debug, Default)]
struct Stats<'t> {
    words: HashMap<&'t str, Vec<usize>>,
    longest: &'t str,
    letters: BTreeMap<char, usize>,
}

impl<'t> Stats<'t> {
    fn of(text: &'t str) -> Self {
        let mut s = Self::default();
        let words = text.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty());
        for (i, w) in words.enumerate() {
            s.words.entry(w).or_default().push(i);
            if w.chars().count() > s.longest.chars().count() {
                s.longest = w;
            }
            for c in w.chars().flat_map(char::to_lowercase) {
                *s.letters.entry(c).or_insert(0) += 1;
            }
        }
        s
    }

    fn top(&self, n: usize) -> Vec<(&'t str, usize)> {
        let mut v: Vec<_> = self.words.iter().map(|(w, at)| (*w, at.len())).collect();
        v.sort_by(|(a, x), (b, y)| y.cmp(x).then_with(|| a.cmp(b)));
        v.truncate(n);
        v
    }
}

fn table<W: Write>(out: &mut W, rows: &[Vec<String>]) -> io::Result<()> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> =
        (0..columns).map(|c| rows.iter().filter_map(|r| r.get(c)).map(|s| s.chars().count()).max().unwrap_or(0)).collect();
    let rule: String = widths.iter().map(|w| "-".repeat(w + 2)).collect::<Vec<_>>().join("+");
    for (i, row) in rows.iter().enumerate() {
        for (c, w) in widths.iter().copied().enumerate() {
            let cell = row.get(c).map(String::as_str).unwrap_or("");
            if c > 0 {
                write!(out, "|")?;
            }
            if cell.parse::<f64>().is_ok() { write!(out, " {cell:>w$} ")? } else { write!(out, " {cell:w$} ")? }
        }
        writeln!(out)?;
        if i == 0 {
            writeln!(out, "{rule}")?;
        }
    }
    out.flush()
}

fn rle(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        let mut n = 1;
        while it.next_if_eq(&c).is_some() {
            n += 1;
        }
        if n > 1 {
            write!(out, "{n}").unwrap();
        }
        out.push(c);
    }
    out
}

fn unrle(s: &str) -> Option<String> {
    let mut out = String::new();
    let mut n = None;
    for c in s.chars() {
        match c.to_digit(10) {
            Some(d) => n = Some(n.unwrap_or(0usize).checked_mul(10)? + d as usize),
            None => out.push_str(&c.to_string().repeat(n.take().unwrap_or(1))),
        }
    }
    n.is_none().then_some(out)
}

fn levenshtein(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = std::mem::replace(&mut row[0], i + 1);
        for (j, &cb) in b.iter().enumerate() {
            let cost = prev + (ca != cb) as usize;
            prev = row[j + 1];
            row[j + 1] = cost.min(prev + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

fn main() -> io::Result<()> {
    let text = "The quick brown fox jumps over the lazy dog, and the dog doesn't mind.\r\n\r\nPneumonoultramicroscopic words\tget broken; schöne Grüße aus Köln too.";
    let clean = normalize(text);
    println!("{} {}", matches!(clean, Cow::Owned(_)), matches!(normalize("x"), Cow::Borrowed("x")));
    let lines = wrap(&clean, 20);
    for l in &lines {
        println!("|{}| {}", justify(l, 20), if let Cow::Owned(_) = l { "owned" } else { "" });
    }
    let s = Stats::of(&clean);
    println!("{:?} longest {:?}", s.top(3), s.longest);
    println!("{:?}", s.letters.iter().filter(|(_, n)| **n >= 9).collect::<Vec<_>>());
    println!("{:?}", s.words["dog"]);

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let rows: Vec<Vec<String>> = ["name,qty,price", "apple,3,0.5", "Käse,12,10.25", "none"]
        .iter()
        .map(|l| l.split(',').map(str::to_owned).collect())
        .collect();
    table(&mut out, &rows)?;
    drop(out);
    let mut buffer = Vec::new();
    table(&mut buffer, &rows[..1])?;
    println!("{:?}", String::from_utf8(buffer).unwrap());

    let e = rle("aaabccddddé");
    println!("{e} {:?} {:?}", unrle(&e), unrle("a3"));
    for (a, b) in [("kitten", "sitting"), ("", "abc"), ("flaw", "lawn"), ("größe", "grosse")] {
        println!("{a} {b} {}", levenshtein(a, b));
    }
    let title: String = "hello wORLD foo".split(' ').map(|w| {
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().chain(c.flat_map(|c| c.to_lowercase())).collect::<String>()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ");
    println!("{title}");
    println!("{:?}", "a,b;c d".split([',', ';', ' ']).rev().collect::<Vec<_>>());
    println!("{:?}", "one  two".rsplitn(2, ' ').collect::<Vec<_>>());
    println!("{:?} {:?}", "x=1=2".rsplit_once('='), "tEST".char_indices().filter(|(_, c)| c.is_uppercase()).map(|(i, _)| i).sum::<usize>());
    writeln!(io::stderr(), "done")?;
    Ok(())
}
