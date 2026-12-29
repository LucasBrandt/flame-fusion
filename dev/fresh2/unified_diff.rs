//! Myers' O(ND) difference algorithm with unified output, plus a patcher that applies the result.

use std::error::Error;
use std::fmt::{self, Display};
use std::hash::Hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Keep { a: usize, b: usize },
    Delete { a: usize },
    Insert { b: usize },
}

fn myers<T: Eq>(a: &[T], b: &[T]) -> Vec<Op> {
    let (n, m) = (a.len() as isize, b.len() as isize);
    let max = n + m;
    let offset = max as usize;
    let mut v = vec![0isize; 2 * max as usize + 2];
    let mut trace: Vec<Vec<isize>> = Vec::new();
    'outer: for d in 0..=max {
        trace.push(v.clone());
        for k in (-d..=d).step_by(2) {
            let idx = |k: isize| (k + offset as isize) as usize;
            let mut x = if k == -d || (k != d && v[idx(k - 1)] < v[idx(k + 1)]) {
                v[idx(k + 1)]
            } else {
                v[idx(k - 1)] + 1
            };
            let mut y = x - k;
            while x < n && y < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[idx(k)] = x;
            if x >= n && y >= m {
                break 'outer;
            }
        }
    }

    let mut ops = Vec::new();
    let (mut x, mut y) = (n, m);
    for (d, v) in trace.iter().enumerate().rev() {
        let d = d as isize;
        let at = |k: isize| v[(k + offset as isize) as usize];
        let k = x - y;
        let prev_k = if k == -d || (k != d && at(k - 1) < at(k + 1)) { k + 1 } else { k - 1 };
        let (prev_x, prev_y) = if d == 0 { (0, 0) } else { (at(prev_k), at(prev_k) - prev_k) };
        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            ops.push(Op::Keep { a: x as usize, b: y as usize });
        }
        if d > 0 {
            if x == prev_x {
                y -= 1;
                ops.push(Op::Insert { b: y as usize });
            } else {
                x -= 1;
                ops.push(Op::Delete { a: x as usize });
            }
        }
    }
    ops.reverse();
    ops
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Hunk {
    old_start: usize,
    old_len: usize,
    new_start: usize,
    new_len: usize,
    lines: Vec<(char, String)>,
}

impl Display for Hunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn range(start: usize, len: usize) -> String {
            match len {
                1 => format!("{start}"),
                0 => format!("{},0", start - 1),
                _ => format!("{start},{len}"),
            }
        }
        writeln!(f, "@@ -{} +{} @@", range(self.old_start, self.old_len), range(self.new_start, self.new_len))?;
        self.lines.iter().try_for_each(|(tag, text)| writeln!(f, "{tag}{text}"))
    }
}

fn hunks(a: &[&str], b: &[&str], context: usize) -> Vec<Hunk> {
    let ops = myers(a, b);
    let changed: Vec<usize> =
        ops.iter().enumerate().filter(|(_, op)| !matches!(op, Op::Keep { .. })).map(|(i, _)| i).collect();
    let mut groups: Vec<(usize, usize)> = Vec::new();
    for i in changed {
        let lo = i.saturating_sub(context);
        let hi = (i + context + 1).min(ops.len());
        match groups.last_mut() {
            Some((_, end)) if lo <= *end => *end = hi,
            _ => groups.push((lo, hi)),
        }
    }
    let (mut ai, mut bi, mut pos) = (0, 0, 0);
    let mut out = Vec::new();
    for (lo, hi) in groups {
        for op in &ops[pos..lo] {
            debug_assert!(matches!(op, Op::Keep { .. }));
            ai += 1;
            bi += 1;
        }
        let mut h = Hunk { old_start: ai + 1, new_start: bi + 1, ..Default::default() };
        for op in &ops[lo..hi] {
            match *op {
                Op::Keep { a: i, .. } => h.lines.push((' ', a[i].to_string())),
                Op::Delete { a: i } => h.lines.push(('-', a[i].to_string())),
                Op::Insert { b: i } => h.lines.push(('+', b[i].to_string())),
            }
        }
        h.old_len = h.lines.iter().filter(|l| l.0 != '+').count();
        h.new_len = h.lines.iter().filter(|l| l.0 != '-').count();
        ai += h.old_len;
        bi += h.new_len;
        pos = hi;
        out.push(h);
    }
    out
}

#[derive(Debug)]
enum PatchError {
    Mismatch { line: usize, expected: String, found: Option<String> },
    BadHeader(String, Box<dyn Error>),
}

impl Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PatchError::Mismatch { line, expected, found: Some(found) } => {
                write!(f, "line {line}: expected {expected:?}, found {found:?}")
            }
            PatchError::Mismatch { line, expected, found: None } => {
                write!(f, "line {line}: expected {expected:?}, found end of file")
            }
            PatchError::BadHeader(h, _) => write!(f, "bad hunk header {h:?}"),
        }
    }
}

impl Error for PatchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            PatchError::BadHeader(_, inner) => Some(inner.as_ref()),
            _ => None,
        }
    }
}

fn parse_range(s: &str) -> Result<(usize, usize), Box<dyn Error>> {
    match s[1..].split_once(',') {
        Some((a, b)) => {
            let (start, len) = (a.parse::<usize>()?, b.parse()?);
            Ok((if len == 0 { start + 1 } else { start }, len))
        }
        None => Ok((s[1..].parse()?, 1)),
    }
}

fn parse_patch(text: &str) -> Result<Vec<Hunk>, PatchError> {
    let mut out: Vec<Hunk> = vec![];
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("@@ ") {
            let parse = || -> Result<Hunk, Box<dyn Error>> {
                let mut parts = h.split(' ');
                let old = parts.next().ok_or("missing old range")?;
                let new = parts.next().ok_or("missing new range")?;
                let ((old_start, old_len), (new_start, new_len)) = (parse_range(old)?, parse_range(new)?);
                Ok(Hunk { old_start, old_len, new_start, new_len, lines: vec![] })
            };
            out.push(parse().map_err(|e| PatchError::BadHeader(line.to_string(), e))?);
        } else if let Some(hunk) = out.last_mut() {
            let mut cs = line.chars();
            if let Some(tag) = cs.next() {
                hunk.lines.push((tag, cs.as_str().to_owned()));
            }
        }
    }
    Ok(out)
}

fn apply(a: &[&str], patch: &[Hunk]) -> Result<Vec<String>, PatchError> {
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    for h in patch {
        if h.old_start - 1 > a.len() {
            let expected = h.lines.first().map(|l| l.1.clone()).unwrap_or_default();
            return Err(PatchError::Mismatch { line: h.old_start, expected, found: None });
        }
        out.extend(a[at..h.old_start - 1].iter().map(|s| s.to_string()));
        at = h.old_start - 1;
        for (tag, text) in &h.lines {
            if *tag != '+' {
                if a.get(at).copied() != Some(text.as_str()) {
                    return Err(PatchError::Mismatch {
                        line: at + 1,
                        expected: text.clone(),
                        found: a.get(at).map(|s| (*s).into()),
                    });
                }
                at += 1;
            }
            if *tag != '-' {
                out.push(text.clone());
            }
        }
    }
    out.extend(a[at..].iter().map(ToString::to_string));
    Ok(out)
}

fn similarity<T: Eq + Hash>(a: &[T], b: &[T]) -> f64 {
    let keeps = myers(a, b).iter().filter(|o| matches!(o, Op::Keep { .. })).count();
    if a.len() + b.len() == 0 { 1.0 } else { 2.0 * keeps as f64 / (a.len() + b.len()) as f64 }
}

fn inline_diff(old: &str, new: &str) -> String {
    let (a, b): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let mut s = String::new();
    let mut mode = ' ';
    for op in myers(&a, &b) {
        let (m, c) = match op {
            Op::Keep { a: i, .. } => (' ', a[i]),
            Op::Delete { a: i } => ('-', a[i]),
            Op::Insert { b: i } => ('+', b[i]),
        };
        if m != mode {
            if mode != ' ' {
                s.push(']');
            }
            if m != ' ' {
                s.push('[');
                s.push(m);
            }
            mode = m;
        }
        s.push(c);
    }
    if mode != ' ' {
        s.push(']');
    }
    s
}

const OLD: &str = "fn main() {\n    let x = 1;\n    let y = 2;\n    println!(\"{}\", x);\n}\n\n// helper\nfn helper() {}\n\nstruct A;\nstruct B;\nstruct C;\nstruct D;\nstruct E;\nstruct F;\nstruct G;\n";
const NEW: &str = "use std::io;\n\nfn main() {\n    let x = 1;\n    println!(\"{}\", x + 1);\n}\n\n// helper\nfn helper() {}\n\nstruct A;\nstruct B;\nstruct C;\nstruct D;\nstruct E2;\nstruct F;\nstruct G;\nstruct H;\n";

fn main() -> Result<(), Box<dyn Error>> {
    let a: Vec<&str> = OLD.lines().collect();
    let b: Vec<&str> = NEW.lines().collect();
    for context in [0, 1, 3] {
        let hs = hunks(&a, &b, context);
        println!("--- old, context {context}\n+++ new");
        let text: String = hs.iter().map(|h| h.to_string()).collect();
        print!("{text}");
        let parsed = parse_patch(&text)?;
        assert_eq!(parsed, hs);
        println!("applies: {}", apply(&a, &parsed)? == b);
    }

    println!("{:?}", myers(b"ABCABBA", b"CBABAC"));
    println!("{}", inline_diff("the quick brown fox", "a quick browner fix"));
    println!("{}", inline_diff("", "all new"));
    println!("{:.4} {:.4} {:.1}", similarity(&a, &b), similarity(b"kitten", b"sitting"), similarity::<u8>(&[], &[]));

    let hs = hunks(&a, &b, 1);
    let mut other = a.clone();
    other[2] = "    let y = 3;";
    println!("{}", apply(&other, &hs).unwrap_err());
    if let Err(e) = apply(&a[..9], &hs[..]) {
        println!("{e}");
    }
    match parse_patch("@@ -1,x +2 @@\n") {
        Err(e) => {
            println!("{e}: {}", e.source().map(|s| s.to_string()).unwrap_or_default());
        }
        Ok(_) => unreachable!(),
    }
    parse_patch("@@ -1,2\n")?;
    Ok(())
}
