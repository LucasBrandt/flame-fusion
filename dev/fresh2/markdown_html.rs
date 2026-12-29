//! Markdown subset to HTML: a block parser producing a tree, and an inline scanner.

use std::collections::HashMap;
use std::fmt::{self, Display, Formatter, Write};
use std::iter::Peekable;
use std::str::Lines;

#[derive(Debug, Clone, PartialEq)]
enum Block<'a> {
    Heading { level: u8, text: &'a str },
    Paragraph(Vec<&'a str>),
    Code { lang: Option<&'a str>, lines: Vec<&'a str> },
    Quote(Vec<Block<'a>>),
    List { ordered: Option<u32>, items: Vec<ListItem<'a>> },
    Table { align: Vec<Align>, header: Vec<&'a str>, rows: Vec<Vec<&'a str>> },
    Rule,
}

#[derive(Debug, Clone, PartialEq)]
struct ListItem<'a> {
    text: &'a str,
    done: Option<bool>,
    children: Vec<Block<'a>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Align {
    #[default]
    None,
    Left,
    Center,
    Right,
}

type Refs<'a> = HashMap<String, (&'a str, Option<&'a str>)>;

struct Escaped<'a>(&'a str);

impl Display for Escaped<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut last = 0;
        for (i, c) in self.0.char_indices() {
            let rep = match c {
                '<' => "&lt;",
                '>' => "&gt;",
                '&' => "&amp;",
                '"' => "&quot;",
                _ => continue,
            };
            f.write_str(&self.0[last..i])?;
            f.write_str(rep)?;
            last = i + c.len_utf8();
        }
        f.write_str(&self.0[last..])
    }
}

fn list_marker(line: &str) -> Option<(usize, Option<u32>, &str)> {
    let indent = line.len() - line.trim_start().len();
    let rest = &line[indent..];
    if let Some(r) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")) {
        return Some((indent, None, r));
    }
    let digits = rest.find(|c: char| !c.is_ascii_digit()).filter(|&n| n > 0)?;
    let (num, tail) = rest.split_at(digits);
    Some((indent, Some(num.parse().ok()?), tail.strip_prefix(". ")?))
}

fn cells(line: &str) -> Vec<&str> {
    line.trim().trim_start_matches('|').trim_end_matches('|').split('|').map(str::trim).collect()
}

fn separator(line: &str) -> Option<Vec<Align>> {
    if !line.contains('-') || !line.contains('|') {
        return None;
    }
    cells(line)
        .into_iter()
        .map(|c| {
            let dashes = c.trim_matches(':');
            if dashes.is_empty() || dashes.bytes().any(|b| b != b'-') {
                return None;
            }
            Some(match (c.starts_with(':'), c.ends_with(':')) {
                (true, true) => Align::Center,
                (true, false) => Align::Left,
                (false, true) => Align::Right,
                (false, false) => Align::None,
            })
        })
        .collect()
}

struct BlockParser<'a, I: Iterator<Item = &'a str>> {
    lines: Peekable<I>,
}

impl<'a, I: Iterator<Item = &'a str>> BlockParser<'a, I> {
    fn blocks(&mut self, refs: &mut Refs<'a>) -> Vec<Block<'a>> {
        let mut out = Vec::new();
        while let Some(line) = self.lines.next() {
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            if let Some((id, target)) = t.strip_prefix('[').and_then(|r| r.split_once("]:")) {
                let (url, title) = match target.trim().split_once(' ') {
                    Some((u, t)) => (u, Some(t.trim().trim_matches('"'))),
                    None => (target.trim(), None),
                };
                refs.insert(id.to_lowercase(), (url, title));
                continue;
            }
            let level = t.bytes().take_while(|&b| b == b'#').count();
            if (1..=6).contains(&level) && t.as_bytes().get(level) == Some(&b' ') {
                out.push(Block::Heading { level: level as u8, text: t[level..].trim_end_matches('#').trim() });
            } else if let Some(info) = t.strip_prefix("```") {
                let lines: Vec<&str> = self.lines.by_ref().take_while(|l| l.trim() != "```").collect();
                out.push(Block::Code { lang: Some(info.trim()).filter(|i| !i.is_empty()), lines });
            } else if t.len() >= 3 && ["-", "*", "_"].iter().any(|r| t.replace(' ', "").trim_matches(r.chars().next().unwrap()).is_empty()) {
                out.push(Block::Rule);
            } else if t.starts_with('>') {
                let mut inner = vec![unquote(line)];
                while let Some(l) = self.lines.next_if(|l| l.trim_start().starts_with('>')) {
                    inner.push(unquote(l));
                }
                out.push(Block::Quote(BlockParser { lines: inner.into_iter().peekable() }.boxed(refs)));
            } else if let Some(first) = list_marker(line) {
                out.push(self.list(first, refs));
            } else if let Some(align) = self.lines.peek().and_then(|l| separator(l)) {
                self.lines.next();
                let mut rows = vec![];
                while let Some(l) = self.lines.next_if(|l| l.contains('|')) {
                    rows.push(cells(l));
                }
                out.push(Block::Table { align, header: cells(line), rows });
            } else {
                let mut text = vec![t];
                while let Some(l) = self.lines.next_if(|l| {
                    let l = l.trim();
                    !l.is_empty() && !l.starts_with(['#', '>']) && !l.starts_with("```") && list_marker(l).is_none()
                }) {
                    text.push(l.trim());
                }
                out.push(Block::Paragraph(text));
            }
        }
        out
    }

    // a trait object here stops the type from growing with each level of quotes
    fn boxed(self, refs: &mut Refs<'a>) -> Vec<Block<'a>>
    where
        I: 'a,
    {
        let it: Box<dyn Iterator<Item = &'a str> + 'a> = Box::new(self.lines);
        BlockParser { lines: it.peekable() }.blocks(refs)
    }

    fn list(&mut self, first: (usize, Option<u32>, &'a str), refs: &mut Refs<'a>) -> Block<'a> {
        let (indent, ordered, mut text) = first;
        let mut items = Vec::new();
        loop {
            let done = match text.get(..4) {
                Some("[ ] ") => Some(false),
                Some("[x] ") | Some("[X] ") => Some(true),
                _ => None,
            };
            if done.is_some() {
                text = &text[4..];
            }
            let mut children = vec![];
            while let Some(nested) = self.lines.peek().and_then(|l| list_marker(l)).filter(|m| m.0 > indent) {
                self.lines.next();
                children.push(self.list(nested, refs));
            }
            items.push(ListItem { text, done, children });
            match self.lines.peek().and_then(|l| list_marker(l)) {
                Some((i, o, t)) if i == indent && o.is_some() == ordered.is_some() => {
                    self.lines.next();
                    text = t;
                }
                _ => return Block::List { ordered, items },
            }
        }
    }
}

fn unquote(l: &str) -> &str {
    let l = l.trim_start();
    l.strip_prefix("> ").or(l.strip_prefix('>')).unwrap_or(l)
}

fn parse(src: &str) -> (Vec<Block<'_>>, Refs<'_>) {
    let mut refs = Refs::new();
    let mut p: BlockParser<'_, Lines<'_>> = BlockParser { lines: src.lines().peekable() };
    (p.blocks(&mut refs), refs)
}

struct Renderer<'r, 'a> {
    refs: &'r Refs<'a>,
    out: String,
    toc: Vec<(u8, String)>,
}

impl<'r, 'a> Renderer<'r, 'a> {
    fn inline(&mut self, text: &str) {
        let mut open: Vec<&'static str> = vec![];
        let mut i = 0;
        while i < text.len() {
            let rest = &text[i..];
            let (marker, tag) = match rest.as_bytes() {
                [b'\\', c, ..] if c.is_ascii_punctuation() => {
                    let _ = write!(self.out, "{}", Escaped(&rest[1..2]));
                    i += 2;
                    continue;
                }
                [b'*', b'*', ..] => ("**", "strong"),
                [b'~', b'~', ..] => ("~~", "del"),
                [b'*', ..] => ("*", "em"),
                [b'`', ..] => {
                    if let Some(end) = rest[1..].find('`') {
                        write!(self.out, "<code>{}</code>", Escaped(&rest[1..=end])).unwrap();
                        i += end + 2;
                        continue;
                    }
                    ("", "")
                }
                [b'!', b'[', ..] | [b'[', ..] => {
                    if let Some(n) = self.link(rest) {
                        i += n;
                        continue;
                    }
                    ("", "")
                }
                _ => ("", ""),
            };
            if marker.is_empty() {
                let c = rest.chars().next().unwrap();
                write!(self.out, "{}", Escaped(&rest[..c.len_utf8()])).unwrap();
                i += c.len_utf8();
                continue;
            }
            if open.last() == Some(&tag) {
                open.pop();
                self.out += &format!("</{tag}>");
            } else if rest[marker.len()..].contains(marker) && !open.contains(&tag) {
                open.push(tag);
                self.out += &format!("<{tag}>");
            } else {
                self.out.push_str(marker);
            }
            i += marker.len();
        }
        while let Some(tag) = open.pop() {
            self.out.extend(["</", tag, ">"]);
        }
    }

    fn link(&mut self, text: &str) -> Option<usize> {
        let image = text.starts_with('!');
        let start = 1 + image as usize;
        let close = start + text[start..].find(']')?;
        let label = &text[start..close];
        let after = &text[close + 1..];
        let (url, title, used) = if let Some(r) = after.strip_prefix('(') {
            let end = r.find(')')?;
            (&r[..end], None, end + 2)
        } else if let Some(r) = after.strip_prefix('[') {
            let end = r.find(']')?;
            let id = if end == 0 { label } else { &r[..end] };
            let &(url, title) = self.refs.get(&id.to_lowercase())?;
            (url, title, end + 2)
        } else {
            return None;
        };
        if image {
            write!(self.out, r#"<img src="{}" alt="{}">"#, Escaped(url), Escaped(label)).ok()?;
        } else {
            write!(self.out, r#"<a href="{}""#, Escaped(url)).ok()?;
            if let Some(t) = title {
                write!(self.out, " title=\"{}\"", Escaped(t)).ok()?;
            }
            self.out.push('>');
            self.inline(label);
            self.out.push_str("</a>");
        }
        Some(close + 1 + used)
    }

    fn block(&mut self, b: &Block<'a>, depth: usize) {
        let pad = "  ".repeat(depth);
        self.out += &pad;
        match b {
            Block::Rule => self.out += "<hr>\n",
            Block::Heading { level, text } => {
                let slug: String = text
                    .to_lowercase()
                    .chars()
                    .filter_map(|c| match c {
                        ' ' | '-' => Some('-'),
                        c if c.is_alphanumeric() => Some(c),
                        _ => None,
                    })
                    .collect();
                write!(self.out, "<h{level} id=\"{slug}\">").unwrap();
                self.inline(text);
                writeln!(self.out, "</h{level}>").unwrap();
                self.toc.push((*level, slug));
            }
            Block::Paragraph(lines) => {
                self.out += "<p>";
                for (i, l) in lines.iter().enumerate() {
                    if i > 0 {
                        self.out.push(' ');
                    }
                    self.inline(l);
                }
                self.out += "</p>\n";
            }
            Block::Code { lang, lines } => {
                let class = lang.map(|l| format!(" class=\"language-{l}\"")).unwrap_or_default();
                write!(self.out, "<pre><code{class}>").unwrap();
                for l in lines {
                    writeln!(self.out, "{}", Escaped(l)).unwrap();
                }
                self.out += "</code></pre>\n";
            }
            Block::Quote(inner) => {
                self.out += "<blockquote>\n";
                inner.iter().for_each(|b| self.block(b, depth + 1));
                writeln!(self.out, "{pad}</blockquote>").unwrap();
            }
            Block::List { ordered, items } => {
                let tag = if ordered.is_some() { "ol" } else { "ul" };
                match ordered {
                    Some(n) if *n != 1 => writeln!(self.out, "<ol start=\"{n}\">").unwrap(),
                    _ => writeln!(self.out, "<{tag}>").unwrap(),
                }
                for item in items {
                    write!(self.out, "{pad}  <li>").unwrap();
                    if let Some(done) = item.done {
                        self.out += if done { "[&#10003;] " } else { "[&nbsp;] " };
                    }
                    self.inline(item.text);
                    if !item.children.is_empty() {
                        self.out.push('\n');
                        for c in &item.children {
                            self.block(c, depth + 2);
                        }
                        write!(self.out, "{pad}  ").unwrap();
                    }
                    self.out += "</li>\n";
                }
                writeln!(self.out, "{pad}</{tag}>").unwrap();
            }
            Block::Table { align, header, rows } => {
                self.out += "<table>\n";
                for (tag, row) in std::iter::once(("th", header)).chain(rows.iter().map(|r| ("td", r))) {
                    write!(self.out, "{pad}  <tr>").unwrap();
                    for (i, a) in align.iter().enumerate() {
                        match a {
                            Align::None => write!(self.out, "<{tag}>"),
                            a => write!(self.out, "<{tag} align={:?}>", format!("{a:?}").to_lowercase()),
                        }
                        .unwrap();
                        self.inline(row.get(i).copied().unwrap_or_default());
                        write!(self.out, "</{tag}>").unwrap();
                    }
                    self.out += "</tr>\n";
                }
                writeln!(self.out, "{pad}</table>").unwrap();
            }
        }
    }
}

const DOC: &str = r#"# The *Tiny* Guide #

Some **bold**, *italic and **both***, `a < b && c`, ~~gone~~
and a \*literal\* star & an unmatched * here.
A [link](http://example.com/?a=1&b=2), a [reference][Ref] and ![logo](l.png).
A [missing][nowhere] one, and `unclosed.

[ref]: https://rust-lang.org "The "Rust" site"

## Lists & things

- one
- two with `code`
  - nested *a*
  - nested b
    1. deep
    2. deeper
- [x] done
- [ ] open

7. seven
8. eight
***
> quoted text
> > deeper **still
>
> - with a list

```rust
fn main() { println!("<{}>", 1 & 2); }

```

| Name | Qty | Price |
|:-----|:---:|------:|
| Nut  | 10  | $0.10 |
| Bolt | 7   |
| **Ünïcode** | — | [x](y) |

#hashtag is no heading
####### nor is this
"#;

fn main() {
    let (blocks, refs) = parse(DOC);
    let mut r = Renderer { refs: &refs, out: String::with_capacity(2048), toc: vec![] };
    for b in &blocks {
        r.block(b, 0);
    }
    print!("{}", r.out);
    println!("-- {} blocks, toc {:?}", blocks.len(), r.toc);
    println!("-- refs {refs:?}");
    if let Some(Block::List { items, .. }) = blocks.iter().find(|b| matches!(b, Block::List { .. })) {
        println!("{:?}", items[1].children);
    }
    let count = blocks.iter().fold(HashMap::new(), |mut m, b| {
        *m.entry(std::mem::discriminant(b)).or_insert(0) += 1;
        m
    });
    let mut counts: Vec<i32> = count.into_values().collect();
    counts.sort();
    println!("{counts:?}");
    println!("{:?}", parse("```\nnever closed").0);
}
